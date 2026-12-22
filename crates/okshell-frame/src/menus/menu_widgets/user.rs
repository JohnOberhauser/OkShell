use okshell_common::watch;
use okshell_i18n::t;
use okshell_services::{UserInfo, user_service};
use relm4::gtk::{self, gdk, gdk_pixbuf, gio, glib, prelude::*};
use relm4::{Component, ComponentParts, ComponentSender};
use std::path::PathBuf;
use std::time::Duration;

const AVATAR_SIZE: i32 = 64;
/// Decoded larger than shown, so the avatar stays sharp on scaled outputs.
const AVATAR_DECODE_SIZE: i32 = AVATAR_SIZE * 3;

#[derive(Debug)]
pub(crate) struct UserModel {
    info: UserInfo,
    os_name: String,
    os_icon: &'static str,
    compositor: String,
    uptime: String,
    uptime_timer: Option<glib::SourceId>,
    avatar: Option<gdk::Texture>,
    /// Identifies the newest avatar load, so a slow older one can't replace it.
    avatar_generation: u64,
}

#[derive(Debug)]
pub(crate) enum UserInput {
    UpdateUptime,
    AvatarLoaded(u64, Option<gdk::Texture>),
}

#[derive(Debug)]
pub(crate) enum UserOutput {}

pub(crate) struct UserInit {}

#[derive(Debug)]
pub(crate) enum UserCommandOutput {
    UserChanged(UserInfo),
}

#[relm4::component(pub)]
impl Component for UserModel {
    type CommandOutput = UserCommandOutput;
    type Input = UserInput;
    type Output = UserOutput;
    type Init = UserInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "user-menu-widget",
            set_orientation: gtk::Orientation::Horizontal,
            set_hexpand: true,
            set_spacing: 16,

            gtk::Box {
                add_css_class: "user-menu-widget-avatar",
                set_overflow: gtk::Overflow::Hidden,
                set_size_request: (AVATAR_SIZE, AVATAR_SIZE),
                // Set explicitly, or the initial's hexpand would propagate up here.
                set_hexpand: false,
                set_halign: gtk::Align::Start,
                set_valign: gtk::Align::Center,

                gtk::Image {
                    set_pixel_size: AVATAR_SIZE,
                    #[watch]
                    set_visible: model.avatar.is_some(),
                    #[watch]
                    set_paintable: model.avatar.as_ref(),
                },

                gtk::Label {
                    add_css_class: "label-xxl-bold",
                    add_css_class: "user-menu-widget-initial",
                    set_hexpand: true,
                    #[watch]
                    set_visible: model.avatar.is_none(),
                    #[watch]
                    set_label: &initial(model.info.display_name()),
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_valign: gtk::Align::Center,
                set_spacing: 4,

                gtk::Box {
                    add_css_class: "user-menu-widget-detail",
                    set_spacing: 8,

                    gtk::Image {
                        set_icon_name: Some(model.os_icon),
                    },

                    gtk::Label {
                        add_css_class: "label-small-variant",
                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                        set_label: &model.os_name,
                    },
                },

                gtk::Box {
                    add_css_class: "user-menu-widget-detail",
                    set_spacing: 8,

                    gtk::Image {
                        set_icon_name: Some(compositor_icon(&model.compositor)),
                    },

                    gtk::Label {
                        add_css_class: "label-small-variant",
                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                        set_label: &model.compositor,
                    },
                },

                gtk::Box {
                    add_css_class: "user-menu-widget-detail",
                    set_spacing: 8,

                    gtk::Image {
                        set_icon_name: Some("hourglass-symbolic"),
                    },

                    gtk::Label {
                        add_css_class: "label-small-variant",
                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                        #[watch]
                        set_label: &model.uptime,
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let service = user_service();

        // Yields the current user first, which also loads the avatar.
        watch!(sender, [service.watch()], |out| {
            let _ = out.send(UserCommandOutput::UserChanged(user_service().info()));
        });

        let sender_clone = sender.clone();
        let uptime_timer = glib::timeout_add_local(Duration::from_secs(60), move || {
            sender_clone.input(UserInput::UpdateUptime);
            glib::ControlFlow::Continue
        });

        let model = UserModel {
            info: service.info(),
            os_name: glib::os_info("PRETTY_NAME")
                .map_or_else(|| "Linux".to_owned(), |name| name.to_string()),
            os_icon: os_icon(glib::os_info("ID").as_deref().unwrap_or_default()),
            compositor: compositor_name(|key| std::env::var(key).ok()),
            uptime: uptime_label(),
            uptime_timer: Some(uptime_timer),
            avatar: None,
            avatar_generation: 0,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            UserInput::UpdateUptime => self.uptime = uptime_label(),
            UserInput::AvatarLoaded(generation, avatar) => {
                if generation == self.avatar_generation {
                    self.avatar = avatar;
                }
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            UserCommandOutput::UserChanged(info) => {
                self.avatar_generation += 1;
                let generation = self.avatar_generation;
                let path = info.avatar.clone();
                self.info = info;

                glib::spawn_future_local(async move {
                    let avatar = match path {
                        Some(path) => load_avatar(path).await,
                        None => None,
                    };
                    // The menu may have closed while the image was decoding.
                    let _ = sender
                        .input_sender()
                        .send(UserInput::AvatarLoaded(generation, avatar));
                });
            }
        }
    }
}

impl Drop for UserModel {
    fn drop(&mut self) {
        if let Some(id) = self.uptime_timer.take() {
            id.remove();
        }
    }
}

/// The distro's logo, by its os-release `ID`, where the icon themes have one.
fn os_icon(id: &str) -> &'static str {
    match id {
        "arch" => "arch-symbolic",
        "fedora" => "fedora-symbolic",
        "nixos" => "nix-symbolic",
        _ => "computer-symbolic",
    }
}

/// The running compositor's name. The compositors' own variables come first,
/// since `XDG_CURRENT_DESKTOP` is sometimes overridden, e.g. to pick a portal.
fn compositor_name(env: impl Fn(&str) -> Option<String>) -> String {
    let var = |key| env(key).filter(|value| !value.is_empty());

    for (key, name) in [
        ("HYPRLAND_INSTANCE_SIGNATURE", "Hyprland"),
        ("NIRI_SOCKET", "niri"),
        ("SWAYSOCK", "Sway"),
    ] {
        if var(key).is_some() {
            return name.to_owned();
        }
    }

    // A colon-separated list, most specific first.
    var("XDG_CURRENT_DESKTOP")
        .and_then(|desktops| {
            desktops
                .split(':')
                .find(|d| !d.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "Wayland".to_owned())
}

/// The compositor's logo, where the icon themes have one.
fn compositor_icon(name: &str) -> &'static str {
    match name {
        "Hyprland" => "hyprland-symbolic",
        _ => "video-display-symbolic",
    }
}

fn uptime_label() -> String {
    let minutes = std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|uptime| parse_uptime_minutes(&uptime))
        .unwrap_or_default();
    let (days, hours, minutes) = split_minutes(minutes);
    if days > 0 {
        t!(
            "user-uptime-days",
            days = days,
            hours = hours,
            minutes = minutes
        )
    } else if hours > 0 {
        t!("user-uptime-hours", hours = hours, minutes = minutes)
    } else {
        t!("user-uptime-minutes", minutes = minutes)
    }
}

/// `/proc/uptime` starts with the seconds since boot, as a decimal.
fn parse_uptime_minutes(uptime: &str) -> Option<u64> {
    let seconds: f64 = uptime.split_whitespace().next()?.parse().ok()?;
    Some(seconds as u64 / 60)
}

fn split_minutes(minutes: u64) -> (u64, u64, u64) {
    (minutes / 1440, minutes / 60 % 24, minutes % 60)
}

/// Shown in place of a missing avatar.
fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

/// Decodes the image on a worker thread, cropped to a centered square. `None`
/// if it's missing or unreadable.
async fn load_avatar(path: PathBuf) -> Option<gdk::Texture> {
    gio::spawn_blocking(move || {
        let (_, width, height) = gdk_pixbuf::Pixbuf::file_info(&path)?;
        // Scale the shorter side to the target; -1 keeps the aspect ratio.
        let (scaled_width, scaled_height) = if width < height {
            (AVATAR_DECODE_SIZE, -1)
        } else {
            (-1, AVATAR_DECODE_SIZE)
        };
        let pixbuf =
            gdk_pixbuf::Pixbuf::from_file_at_scale(&path, scaled_width, scaled_height, true)
                .ok()?;
        let side = pixbuf.width().min(pixbuf.height());
        // A subpixbuf shares its parent's pixels; copy to get only the square.
        let square = pixbuf
            .new_subpixbuf(
                (pixbuf.width() - side) / 2,
                (pixbuf.height() - side) / 2,
                side,
                side,
            )
            .copy()?;
        let format = if square.has_alpha() {
            gdk::MemoryFormat::R8g8b8a8
        } else {
            gdk::MemoryFormat::R8g8b8
        };
        let bytes = square.pixel_bytes()?;
        Some(
            gdk::MemoryTexture::new(side, side, format, &bytes, square.rowstride() as usize)
                .upcast(),
        )
    })
    .await
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compositor(vars: &[(&str, &str)]) -> String {
        compositor_name(|key| {
            vars.iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    #[test]
    fn compositor_variables_beat_the_desktop_name() {
        let vars = [
            ("XDG_CURRENT_DESKTOP", "GNOME"),
            ("HYPRLAND_INSTANCE_SIGNATURE", "abc"),
        ];
        assert_eq!(compositor(&vars), "Hyprland");
    }

    #[test]
    fn unknown_compositors_use_the_desktop_name() {
        assert_eq!(
            compositor(&[("XDG_CURRENT_DESKTOP", "river:wlroots")]),
            "river"
        );
        assert_eq!(compositor(&[("XDG_CURRENT_DESKTOP", "")]), "Wayland");
        assert_eq!(compositor(&[]), "Wayland");
    }

    #[test]
    fn uptime_is_read_in_whole_minutes() {
        assert_eq!(parse_uptime_minutes("119.99 400.12\n"), Some(1));
        assert_eq!(parse_uptime_minutes(""), None);
    }

    #[test]
    fn minutes_split_into_days_hours_and_minutes() {
        assert_eq!(split_minutes(59), (0, 0, 59));
        assert_eq!(split_minutes(2 * 1440 + 3 * 60 + 4), (2, 3, 4));
    }

    #[test]
    fn initial_is_the_uppercased_first_letter() {
        assert_eq!(initial("sam"), "S");
        assert_eq!(initial("élan"), "É");
        assert_eq!(initial(""), "");
    }
}
