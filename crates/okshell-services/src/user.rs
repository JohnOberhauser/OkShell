//! The current user's name and avatar, from AccountsService.
//!
//! The passwd entry fills in when AccountsService can't be reached, so there
//! is always a name to show.

use futures::StreamExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use tokio::sync::watch;
use tokio_stream::wrappers::WatchStream;
use tracing::warn;
use zbus::proxy::CacheProperties;
use zbus::{Connection, OwnedObjectPath, proxy};

#[proxy(
    interface = "org.freedesktop.Accounts",
    default_service = "org.freedesktop.Accounts",
    default_path = "/org/freedesktop/Accounts"
)]
trait Accounts {
    fn find_user_by_id(&self, id: i64) -> zbus::Result<OwnedObjectPath>;
}

#[proxy(
    interface = "org.freedesktop.Accounts.User",
    default_service = "org.freedesktop.Accounts"
)]
trait AccountsUser {
    /// Emitted for any change to the user, instead of `PropertiesChanged`.
    #[zbus(signal)]
    fn changed(&self) -> zbus::Result<()>;

    fn set_real_name(&self, name: &str) -> zbus::Result<()>;

    /// Copies the image at this absolute path. An empty path removes the icon.
    fn set_icon_file(&self, filename: &str) -> zbus::Result<()>;

    #[zbus(property)]
    fn user_name(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn real_name(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn icon_file(&self) -> zbus::Result<String>;
}

/// Where AccountsService keeps the avatars it was given.
const ICON_DIR: &str = "/var/lib/AccountsService/icons";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserInfo {
    pub username: String,
    /// The full name, if one is set.
    pub real_name: Option<String>,
    /// The avatar image. The file isn't guaranteed to exist or be readable.
    pub avatar: Option<PathBuf>,
}

impl UserInfo {
    /// The full name, or the username when there isn't one.
    pub fn display_name(&self) -> &str {
        self.real_name.as_deref().unwrap_or(&self.username)
    }

    /// Whether the avatar was set through AccountsService, so it can be removed
    /// there. Otherwise it's a file of the user's own, like `~/.face`.
    pub fn has_removable_avatar(&self) -> bool {
        self.avatar
            .as_ref()
            .is_some_and(|path| path.starts_with(ICON_DIR) && path.exists())
    }

    fn new(username: String, real_name: &str, avatar: &str) -> Self {
        let real_name = real_name.trim();
        Self {
            username,
            real_name: (!real_name.is_empty()).then(|| real_name.to_owned()),
            avatar: (!avatar.is_empty()).then(|| PathBuf::from(avatar)),
        }
    }

    fn from_passwd() -> Self {
        match nix::unistd::User::from_uid(nix::unistd::getuid()) {
            Ok(Some(user)) => Self::new(user.name, gecos_name(&user.gecos.to_string_lossy()), ""),
            Ok(None) => {
                warn!("no passwd entry for the current user");
                Self::default()
            }
            Err(err) => {
                warn!(error = %err, "cannot read the current user's passwd entry");
                Self::default()
            }
        }
    }
}

/// The full name is the first comma-separated GECOS field.
fn gecos_name(gecos: &str) -> &str {
    gecos.split(',').next().unwrap_or_default()
}

pub struct UserService {
    /// Unset when AccountsService is unavailable.
    proxy: OnceLock<AccountsUserProxy<'static>>,
    info: watch::Sender<UserInfo>,
}

impl UserService {
    /// Never fails: without AccountsService the info comes from passwd and
    /// doesn't update.
    pub async fn new() -> Arc<Self> {
        let service = Arc::new(Self {
            proxy: OnceLock::new(),
            info: watch::Sender::new(UserInfo::from_passwd()),
        });
        if let Err(err) = service.connect().await {
            warn!(error = %err, "AccountsService unavailable, no user avatar");
        }
        service
    }

    async fn connect(self: &Arc<Self>) -> zbus::Result<()> {
        let connection = Connection::system().await?;
        let uid = i64::from(nix::unistd::getuid().as_raw());
        let path = AccountsProxy::new(&connection)
            .await?
            .find_user_by_id(uid)
            .await?;
        // Changes arrive through `Changed`, so cached properties would go stale.
        let proxy = AccountsUserProxy::builder(&connection)
            .path(path)
            .cache_properties(CacheProperties::No)
            .build()
            .await?;

        // Subscribe before the first read so no change is missed.
        let mut changes = proxy.receive_changed().await?;
        self.info.send_replace(read_user(&proxy).await?);
        self.proxy.set(proxy.clone()).ok();

        let service = self.clone();
        tokio::spawn(async move {
            while changes.next().await.is_some() {
                match read_user(&proxy).await {
                    // Sent even if equal: a new avatar can reuse the old path.
                    Ok(info) => {
                        service.info.send_replace(info);
                    }
                    Err(err) => warn!(error = %err, "cannot read user from AccountsService"),
                }
            }
        });

        Ok(())
    }

    /// Whether the user can be changed.
    pub fn available(&self) -> bool {
        self.proxy.get().is_some()
    }

    pub async fn set_real_name(&self, name: &str) -> zbus::Result<()> {
        self.proxy()?.set_real_name(name).await
    }

    /// Uses a copy of the image at `path` as the avatar, or none.
    pub async fn set_avatar(&self, path: Option<&Path>) -> zbus::Result<()> {
        let path = match path {
            Some(path) => path
                .to_str()
                .ok_or_else(|| zbus::Error::Failure("avatar path isn't UTF-8".into()))?,
            None => "",
        };
        self.proxy()?.set_icon_file(path).await
    }

    fn proxy(&self) -> zbus::Result<&AccountsUserProxy<'static>> {
        self.proxy
            .get()
            .ok_or_else(|| zbus::Error::Failure("AccountsService unavailable".into()))
    }

    pub fn info(&self) -> UserInfo {
        self.info.borrow().clone()
    }

    /// Yields the current value, then every change.
    pub fn watch(&self) -> WatchStream<UserInfo> {
        WatchStream::new(self.info.subscribe())
    }
}

async fn read_user(proxy: &AccountsUserProxy<'_>) -> zbus::Result<UserInfo> {
    let (username, real_name, avatar) =
        tokio::try_join!(proxy.user_name(), proxy.real_name(), proxy.icon_file())?;
    Ok(UserInfo::new(username, &real_name, &avatar))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_name_prefers_the_real_name() {
        let info = UserInfo::new("sam".into(), "Sam Doe", "/icons/sam");
        assert_eq!(info.display_name(), "Sam Doe");
        assert_eq!(info.avatar, Some(PathBuf::from("/icons/sam")));
    }

    #[test]
    fn blank_fields_are_unset() {
        let info = UserInfo::new("sam".into(), "  ", "");
        assert_eq!(info.display_name(), "sam");
        assert_eq!(info.avatar, None);
    }

    #[test]
    fn gecos_name_stops_at_the_first_comma() {
        assert_eq!(gecos_name("Sam Doe,Room 1,,"), "Sam Doe");
        assert_eq!(gecos_name(""), "");
    }
}
