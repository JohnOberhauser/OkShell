//! Removable disk discovery and mounting through UDisks2.
//!
//! UDisks2 is the system service that lets an unprivileged user mount
//! removable media (polkit decides who may). Everything here talks to it
//! over the system bus; if the service isn't available the watcher logs
//! once and never reports any disks.

use futures::StreamExt;
use notify_rust::Notification;
use okshell_i18n::t;
use relm4::gtk::gio::prelude::FileExt;
use relm4::gtk::{gio, glib};
use relm4::{Component, ComponentSender};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::OnceCell;
use tracing::warn;
use zbus::fdo::ObjectManagerProxy;
use zbus::message::Type as MessageType;
use zbus::names::OwnedInterfaceName;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath, OwnedVariant, proxy};

const UDISKS_SERVICE: &str = "org.freedesktop.UDisks2";
const UDISKS_PATH: &str = "/org/freedesktop/UDisks2";
const BLOCK_IFACE: &str = "org.freedesktop.UDisks2.Block";
const FILESYSTEM_IFACE: &str = "org.freedesktop.UDisks2.Filesystem";
const DRIVE_IFACE: &str = "org.freedesktop.UDisks2.Drive";

/// Buses that are always treated as removable, even when the drive doesn't
/// set `Removable` (many USB SSDs and card readers report it as false).
const REMOVABLE_BUSES: [&str; 3] = ["usb", "sdio", "ieee1394"];

/// How long to wait for UDisks2 to go quiet before re-reading its state.
/// Plugging in a disk emits a burst of signals; this collapses them.
const SETTLE_DELAY: Duration = Duration::from_millis(250);

#[proxy(
    interface = "org.freedesktop.UDisks2.Filesystem",
    default_service = "org.freedesktop.UDisks2"
)]
trait UDisksFilesystem {
    fn mount(&self, options: HashMap<&str, zbus::Variant<'_>>) -> zbus::Result<String>;
    fn unmount(&self, options: HashMap<&str, zbus::Variant<'_>>) -> zbus::Result<()>;
}

/// A mountable filesystem on a removable drive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovableVolume {
    /// UDisks2 object path of the block device, used to mount and unmount it.
    pub object_path: String,
    /// Filesystem label, falling back to the drive name or device path.
    pub label: String,
    /// Device node, such as `/dev/sdb1`.
    pub device: String,
    /// Size in bytes.
    pub size: u64,
    pub mount_points: Vec<PathBuf>,
}

impl RemovableVolume {
    pub fn mount_point(&self) -> Option<&PathBuf> {
        self.mount_points.first()
    }

    pub fn is_mounted(&self) -> bool {
        !self.mount_points.is_empty()
    }
}

static SYSTEM_BUS: OnceCell<Connection> = OnceCell::const_new();

async fn system_bus() -> zbus::Result<Connection> {
    SYSTEM_BUS
        .get_or_try_init(Connection::system)
        .await
        .cloned()
}

type Properties = HashMap<String, OwnedVariant>;

fn interface<'a>(
    interfaces: &'a HashMap<OwnedInterfaceName, Properties>,
    name: &str,
) -> Option<&'a Properties> {
    interfaces
        .iter()
        .find(|(iface, _)| iface.as_str() == name)
        .map(|(_, props)| props)
}

fn property<T>(props: &Properties, key: &str) -> Option<T>
where
    T: TryFrom<OwnedVariant>,
{
    props.get(key)?.clone().try_into().ok()
}

/// UDisks2 sends paths as NUL-terminated byte arrays.
fn bytes_to_string(mut bytes: Vec<u8>) -> String {
    while bytes.last() == Some(&0) {
        bytes.pop();
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Lists every mountable filesystem on a removable drive, sorted by device.
pub async fn list_removable_volumes() -> zbus::Result<Vec<RemovableVolume>> {
    let conn = system_bus().await?;
    let manager = ObjectManagerProxy::builder(&conn)
        .destination(UDISKS_SERVICE)
        .path(UDISKS_PATH)
        .build()
        .await?;
    let objects = manager.get_managed_objects().await?;

    // Drive object path -> display name, for removable drives only.
    let drives: HashMap<&str, String> = objects
        .iter()
        .filter_map(|(path, interfaces)| {
            let drive = interface(interfaces, DRIVE_IFACE)?;
            let bus = property::<String>(drive, "ConnectionBus").unwrap_or_default();
            let removable = property::<bool>(drive, "Removable").unwrap_or(false)
                || property::<bool>(drive, "MediaRemovable").unwrap_or(false)
                || REMOVABLE_BUSES.contains(&bus.as_str());
            if !removable {
                return None;
            }
            let vendor = property::<String>(drive, "Vendor").unwrap_or_default();
            let model = property::<String>(drive, "Model").unwrap_or_default();
            let name = format!("{} {}", vendor.trim(), model.trim())
                .trim()
                .to_string();
            Some((path.as_str(), name))
        })
        .collect();

    let mut volumes: Vec<RemovableVolume> = objects
        .iter()
        .filter_map(|(path, interfaces)| {
            let block = interface(interfaces, BLOCK_IFACE)?;
            let filesystem = interface(interfaces, FILESYSTEM_IFACE)?;

            if property::<bool>(block, "HintIgnore").unwrap_or(false)
                || property::<String>(block, "IdUsage").as_deref() != Some("filesystem")
            {
                return None;
            }

            let drive_path = property::<OwnedObjectPath>(block, "Drive")?;
            let drive_name = drives.get(drive_path.as_str())?;

            let device = property::<Vec<u8>>(block, "PreferredDevice")
                .or_else(|| property::<Vec<u8>>(block, "Device"))
                .map(bytes_to_string)
                .unwrap_or_default();

            let label = property::<String>(block, "IdLabel")
                .filter(|label| !label.trim().is_empty())
                .or_else(|| Some(drive_name.clone()).filter(|name| !name.is_empty()))
                .unwrap_or_else(|| device.clone());

            let mount_points = property::<Vec<Vec<u8>>>(filesystem, "MountPoints")
                .unwrap_or_default()
                .into_iter()
                .map(|point| PathBuf::from(bytes_to_string(point)))
                .collect();

            Some(RemovableVolume {
                object_path: path.to_string(),
                label,
                device,
                size: property::<u64>(block, "Size").unwrap_or(0),
                mount_points,
            })
        })
        .collect();

    volumes.sort_by(|a, b| a.device.cmp(&b.device));
    Ok(volumes)
}

async fn filesystem_proxy(object_path: &str) -> zbus::Result<UDisksFilesystemProxy<'static>> {
    let conn = system_bus().await?;
    UDisksFilesystemProxy::builder(&conn)
        .path(object_path.to_owned())
        .build()
        .await
}

/// Mounts a volume and returns where it was mounted. UDisks2 asks the
/// user's polkit agent for authorization when the system's rules need it.
/// On failure, returns a message for the user.
pub async fn mount_volume(object_path: &str) -> Result<PathBuf, String> {
    let result = async {
        filesystem_proxy(object_path)
            .await?
            .mount(HashMap::new())
            .await
    }
    .await;

    result.map(PathBuf::from).map_err(|e| {
        warn!(error = %e, object_path, "Failed to mount removable disk");
        error_message(&e)
    })
}

/// Unmounts a volume. On failure, returns a message for the user.
pub async fn unmount_volume(object_path: &str) -> Result<(), String> {
    let result = async {
        filesystem_proxy(object_path)
            .await?
            .unmount(HashMap::new())
            .await
    }
    .await;

    result.map_err(|e| {
        warn!(error = %e, object_path, "Failed to unmount removable disk");
        error_message(&e)
    })
}

/// UDisks2's own description when it gave one (e.g. "target is busy"),
/// otherwise the D-Bus error.
fn error_message(error: &zbus::Error) -> String {
    match error {
        zbus::Error::MethodError(_, Some(detail), _) => detail.clone(),
        other => other.to_string(),
    }
}

/// Calls `on_change` with the current removable volumes, then again
/// whenever UDisks2 reports a change (a disk added or removed, mounted or
/// unmounted). Returns only if UDisks2 can't be reached or the bus closes.
pub async fn watch_removable_volumes(mut on_change: impl FnMut(Vec<RemovableVolume>)) {
    let conn = match system_bus().await {
        Ok(conn) => conn,
        Err(e) => {
            warn!(error = %e, "Cannot connect to the system bus; removable disks are unavailable");
            return;
        }
    };

    // Subscribe before the first read so no change slips in between.
    let rule = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .path_namespace(UDISKS_PATH)
        .build();
    let stream = match rule {
        Ok(rule) => MessageStream::for_match_rule(rule, &conn, None).await,
        Err(e) => Err(e),
    };
    let mut stream = match stream {
        Ok(stream) => stream,
        Err(e) => {
            warn!(error = %e, "Cannot watch UDisks2; removable disks are unavailable");
            return;
        }
    };

    match list_removable_volumes().await {
        Ok(volumes) => on_change(volumes),
        Err(e) => {
            warn!(error = %e, "UDisks2 is unavailable; is udisks2 installed? Removable disks will not be shown");
            return;
        }
    }

    while stream.next().await.is_some() {
        loop {
            match tokio::time::timeout(SETTLE_DELAY, stream.next()).await {
                Ok(Some(_)) => continue,
                Ok(None) => return,
                Err(_) => break,
            }
        }

        match list_removable_volumes().await {
            Ok(volumes) => on_change(volumes),
            Err(e) => warn!(error = %e, "Failed to read removable disks from UDisks2"),
        }
    }
}

/// Runs [`watch_removable_volumes`] for a component until it shuts down.
pub fn spawn_removable_volumes_watcher<C>(
    sender: &ComponentSender<C>,
    map_volumes: impl Fn(Vec<RemovableVolume>) -> C::CommandOutput + Send + Sync + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    sender.command(move |out, shutdown| async move {
        let watch = watch_removable_volumes(|volumes| {
            let _ = out.send(map_volumes(volumes));
        });

        tokio::select! {
            () = shutdown.wait() => {}
            () = watch => {}
        }
    });
}

/// Opens a folder in the user's default file manager. Safe to call from any
/// thread: the launch happens on the GTK main loop.
pub fn open_in_file_manager(label: String, path: PathBuf) {
    glib::MainContext::default().invoke(move || {
        let uri = gio::File::for_path(&path).uri();
        if let Err(e) = gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>) {
            warn!(error = %e, path = %path.display(), "Failed to open removable disk");
            show_notification(
                t!("removable-disk-open-failed", label = label.as_str()),
                e.to_string(),
            );
        }
    });
}

/// Shows a plain notification without blocking the caller.
pub fn show_notification(summary: String, body: String) {
    std::thread::spawn(move || {
        Notification::new()
            .summary(&summary)
            .body(&body)
            .appname("okshell")
            .icon("usb-symbolic")
            .show()
            .ok();
    });
}
