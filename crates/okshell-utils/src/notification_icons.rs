//! The images on a notification: the sending app's icon, and the picture that
//! came with it, like a sender's photo or an album cover.

use crate::app_icon::app_icon::{FilterParams, app_icon_file, themed_icon_file};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::notifications::NotificationsStoreFields;
use okshell_config::schema::theme::{IconsStoreFields, ThemeStoreFields};
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::{self, gdk, gio, glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use wayle_notification::core::notification::Notification;

const APP_ICON_SIZE: i32 = 16;
const PICTURE_SIZE: i32 = 48;
/// Decoded larger than shown, so images stay sharp on scaled outputs.
const DECODE_SCALE: i32 = 3;

/// Follows changes to the icon theme, the color scheme and the filter settings.
#[derive(Debug)]
pub struct NotificationIcons {
    inner: Rc<Inner>,
    _effects: EffectScope,
}

#[derive(Debug)]
struct Inner {
    app_icon: gtk::Image,
    picture: gtk::Image,
    sources: RefCell<Sources>,
    /// Counts loads, so a slow older one can't replace a newer one.
    generation: Cell<u64>,
}

/// Where a notification's images can come from.
#[derive(Debug, Clone, Default, PartialEq)]
struct Sources {
    /// An image specific to this notification, like a sender's photo.
    picture: Option<PathBuf>,
    /// Usually the app's own logo, so it's only used if there's no themed icon.
    app_icon_file: Option<PathBuf>,
    /// Icon names the notification asked for, best first.
    icon_names: Vec<String>,
    /// What the sending app calls itself, best first.
    apps: Vec<String>,
}

impl NotificationIcons {
    pub fn new(notification: &Notification) -> Self {
        let app_icon = gtk::Image::new();
        app_icon.set_pixel_size(APP_ICON_SIZE);
        app_icon.set_margin_end(6);
        app_icon.set_visible(false);

        let picture = gtk::Image::new();
        picture.add_css_class("notification-picture");
        picture.set_pixel_size(PICTURE_SIZE);
        picture.set_overflow(gtk::Overflow::Hidden);
        picture.set_valign(gtk::Align::Start);
        picture.set_visible(false);

        let inner = Rc::new(Inner {
            app_icon,
            picture,
            sources: RefCell::default(),
            generation: Cell::default(),
        });

        let mut effects = EffectScope::new();
        let weak = Rc::downgrade(&inner);
        effects.push(move |previous| {
            let config = config_manager().config();
            config.clone().notifications().apply_theme_filter().get();
            let theme = config.theme();
            custom_themes().track(&theme.clone().theme().get());
            let icons = theme.icons();
            icons.clone().app_icon_theme().get();
            icons.clone().filter_strength().get();
            icons.clone().monochrome_strength().get();
            icons.contrast_strength().get();

            // Nothing changed yet on the first run.
            if previous.is_some()
                && let Some(inner) = weak.upgrade()
            {
                inner.reload();
            }
        });

        let icons = Self {
            inner,
            _effects: effects,
        };
        icons.set_notification(notification);
        icons
    }

    pub fn app_icon(&self) -> &gtk::Image {
        &self.inner.app_icon
    }

    pub fn picture(&self) -> &gtk::Image {
        &self.inner.picture
    }

    pub fn set_notification(&self, notification: &Notification) {
        let sources = Sources::new(
            notification.image_path.get(),
            notification.app_icon.get(),
            notification.desktop_entry.get(),
            notification.app_name.get(),
        );
        // Take up the space right away, so the popup doesn't grow once it loads.
        self.inner.picture.set_visible(sources.picture.is_some());
        self.inner.picture.set_paintable(gdk::Paintable::NONE);
        self.inner.sources.replace(sources);
        self.inner.reload();
    }
}

impl Inner {
    fn reload(self: &Rc<Self>) {
        let generation = self.generation.get() + 1;
        self.generation.set(generation);

        let sources = self.sources.borrow().clone();
        let theme = config_manager().config().theme();
        let icon_theme = theme.clone().icons().app_icon_theme().get_untracked();
        let filter = filter();

        if let Some(path) = sources.picture.clone() {
            let this = self.clone();
            let filter = filter.clone();
            glib::spawn_future_local(async move {
                let texture =
                    gio::spawn_blocking(move || filter.load(&path, PICTURE_SIZE * DECODE_SCALE))
                        .await
                        .ok()
                        .flatten();
                if this.generation.get() == generation {
                    this.picture.set_visible(texture.is_some());
                    this.picture.set_paintable(texture.as_ref());
                }
            });
        }

        // GTK draws symbolic icons in the text color, so they always match.
        if let Some(name) = sources.icon_names.first()
            && name.ends_with("-symbolic")
            && gtk_has_icon(name)
        {
            self.app_icon.set_icon_name(Some(name));
            self.app_icon.set_visible(true);
            return;
        }

        let this = self.clone();
        glib::spawn_future_local(async move {
            let Sources {
                picture,
                app_icon_file: icon_file,
                icon_names,
                apps,
            } = sources;
            let names = icon_names.clone();
            let icon_filter = filter.clone();
            let texture = gio::spawn_blocking(move || {
                let path = themed_icon_file(&icon_theme, &names)
                    .or_else(|| apps.iter().find_map(|app| app_icon_file(&icon_theme, app)))?;
                icon_filter.load(&path, APP_ICON_SIZE * DECODE_SCALE)
            })
            .await
            .ok()
            .flatten();

            if this.generation.get() != generation {
                return;
            }
            if let Some(texture) = texture {
                this.app_icon.set_paintable(Some(&texture));
                this.app_icon.set_visible(true);
            } else if let Some(name) = icon_names.iter().find(|name| gtk_has_icon(name)) {
                this.app_icon.set_icon_name(Some(name));
                this.app_icon.set_visible(true);
            } else {
                this.app_icon.set_visible(false);
                let Some(path) = icon_file else {
                    return;
                };
                // Scripts send pictures this way too (`notify-send -i`), so show
                // it large unless there's already a picture.
                let (image, size) = if picture.is_none() {
                    (&this.picture, PICTURE_SIZE)
                } else {
                    (&this.app_icon, APP_ICON_SIZE)
                };
                let texture = gio::spawn_blocking(move || filter.load(&path, size * DECODE_SCALE))
                    .await
                    .ok()
                    .flatten();
                if this.generation.get() == generation {
                    image.set_visible(texture.is_some());
                    image.set_paintable(texture.as_ref());
                }
            }
        });
    }
}

/// Notifications turn the filter on by themselves, but share its strengths with
/// the other app icons.
fn filter() -> FilterParams {
    let config = config_manager().config();
    let apply = config
        .clone()
        .notifications()
        .apply_theme_filter()
        .get_untracked();
    let theme = config.theme();
    let color_theme = theme.clone().theme().get_untracked();
    let icons = theme.icons();
    FilterParams::new(
        &color_theme,
        apply,
        icons.clone().filter_strength().get_untracked().get(),
        icons.clone().monochrome_strength().get_untracked().get(),
        icons.contrast_strength().get_untracked().get(),
    )
}

fn gtk_has_icon(name: &str) -> bool {
    gdk::Display::default()
        .is_some_and(|display| gtk::IconTheme::for_display(&display).has_icon(name))
}

impl Sources {
    fn new(
        image_path: Option<String>,
        app_icon: Option<String>,
        desktop_entry: Option<String>,
        app_name: Option<String>,
    ) -> Self {
        let mut sources = Self {
            apps: [desktop_entry, app_name]
                .into_iter()
                .flatten()
                .filter(|app| !app.is_empty())
                .collect(),
            ..Self::default()
        };
        // Both can be a file or an icon name.
        let image_path = image_path.unwrap_or_default();
        let app_icon = app_icon.unwrap_or_default();
        sources.picture = file_path(&image_path);
        sources.app_icon_file = file_path(&app_icon);
        for name in [image_path, app_icon] {
            if !name.is_empty() && !name.contains('/') && !sources.icon_names.contains(&name) {
                sources.icon_names.push(name);
            }
        }
        sources
    }
}

/// The path in `value` if it's an absolute path or a `file://` address.
fn file_path(value: &str) -> Option<PathBuf> {
    if value.starts_with('/') {
        Some(PathBuf::from(value))
    } else if value.starts_with("file://") {
        gio::File::for_uri(value).path()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sources(image_path: &str, app_icon: &str) -> Sources {
        Sources::new(
            Some(image_path.to_string()),
            Some(app_icon.to_string()),
            None,
            None,
        )
    }

    #[test]
    fn files_are_pictures_and_names_are_icons() {
        let both = sources("/tmp/photo.png", "discord");
        assert_eq!(both.picture, Some(PathBuf::from("/tmp/photo.png")));
        assert_eq!(both.icon_names, ["discord"]);

        let address = sources("file:///tmp/my%20cover.png", "");
        assert_eq!(address.picture, Some(PathBuf::from("/tmp/my cover.png")));
        assert!(address.icon_names.is_empty());
    }

    #[test]
    fn an_app_icon_file_is_not_a_picture() {
        // kitty sends its own logo this way.
        let logo = sources("", "/usr/lib/kitty/logo/kitty.png");
        assert_eq!(logo.picture, None);
        assert_eq!(
            logo.app_icon_file,
            Some(PathBuf::from("/usr/lib/kitty/logo/kitty.png"))
        );
    }

    #[test]
    fn the_image_wins_over_the_app_icon() {
        let files = sources("/tmp/photo.png", "/tmp/logo.png");
        assert_eq!(files.picture, Some(PathBuf::from("/tmp/photo.png")));
        assert_eq!(files.app_icon_file, Some(PathBuf::from("/tmp/logo.png")));
        assert_eq!(
            sources("mail-unread", "thunderbird").icon_names,
            ["mail-unread", "thunderbird"]
        );
        assert_eq!(sources("firefox", "firefox").icon_names, ["firefox"]);
    }

    #[test]
    fn web_addresses_and_relative_paths_are_ignored() {
        assert_eq!(
            sources("https://example.com/a.png", "../a.png"),
            Sources::default()
        );
    }

    #[test]
    fn the_desktop_entry_is_tried_before_the_app_name() {
        let sources = Sources::new(
            None,
            None,
            Some("org.telegram.desktop".to_string()),
            Some("Telegram".to_string()),
        );
        assert_eq!(sources.apps, ["org.telegram.desktop", "Telegram"]);
    }
}
