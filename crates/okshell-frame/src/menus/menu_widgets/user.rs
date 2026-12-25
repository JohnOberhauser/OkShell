use okshell_common::avatar::Avatar;
use okshell_common::watch;
use okshell_i18n::t;
use okshell_services::{UserInfo, user_service};
use relm4::gtk::{self, glib, prelude::*};
use relm4::{Component, ComponentParts, ComponentSender};
use std::time::Duration;

const AVATAR_SIZE: i32 = 64;

#[derive(Debug)]
pub(crate) struct UserModel {
    avatar: Avatar,
    os_name: String,
    os_icon: &'static str,
    compositor: String,
    uptime: String,
    uptime_timer: Option<glib::SourceId>,
}

#[derive(Debug)]
pub(crate) enum UserInput {
    UpdateUptime,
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

            model.avatar.widget().clone() {},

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
            avatar: Avatar::new(AVATAR_SIZE, "label-xxl-bold"),
            os_name: glib::os_info("PRETTY_NAME")
                .map_or_else(|| "Linux".to_owned(), |name| name.to_string()),
            os_icon: os_icon(glib::os_info("ID").as_deref().unwrap_or_default()),
            compositor: compositor_name(|key| std::env::var(key).ok()),
            uptime: uptime_label(),
            uptime_timer: Some(uptime_timer),
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            UserInput::UpdateUptime => self.uptime = uptime_label(),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            UserCommandOutput::UserChanged(info) => {
                self.avatar
                    .set_user(info.display_name(), info.avatar.clone());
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
        ("NIRI_SOCKET", "Niri"),
        ("UMBRIEL_SOCKET", "Umbriel"),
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
        "Niri" => "niri-symbolic",
        "Sway" => "sway-symbolic",
        "Umbriel" => "umbriel-symbolic",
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
}
