use okshell_common::watch;
use okshell_services::{UserInfo, user_service};
use relm4::gtk::{self, gdk, gdk_pixbuf, gio, glib, prelude::*};
use relm4::{Component, ComponentParts, ComponentSender};
use std::path::PathBuf;

const AVATAR_SIZE: i32 = 40;
/// Decoded larger than shown, so the avatar stays sharp on scaled outputs.
const AVATAR_DECODE_SIZE: i32 = AVATAR_SIZE * 3;

#[derive(Debug)]
pub(crate) struct UserModel {
    info: UserInfo,
    hostname: String,
    avatar: Option<gdk::Texture>,
    /// Identifies the newest avatar load, so a slow older one can't replace it.
    avatar_generation: u64,
}

#[derive(Debug)]
pub(crate) enum UserInput {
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
            // With the CSS padding, starts the text where the revealer rows do.
            set_spacing: 14,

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
                    add_css_class: "label-large-bold",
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

                gtk::Label {
                    add_css_class: "label-medium-bold",
                    add_css_class: "user-menu-widget-name",
                    set_halign: gtk::Align::Start,
                    set_ellipsize: gtk::pango::EllipsizeMode::End,
                    #[watch]
                    set_label: model.info.display_name(),
                },

                gtk::Label {
                    add_css_class: "label-small-variant",
                    add_css_class: "user-menu-widget-host",
                    set_halign: gtk::Align::Start,
                    set_ellipsize: gtk::pango::EllipsizeMode::End,
                    #[watch]
                    set_label: &format!("{}@{}", model.info.username, model.hostname),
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

        let model = UserModel {
            info: service.info(),
            hostname: glib::host_name().to_string(),
            avatar: None,
            avatar_generation: 0,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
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

    #[test]
    fn initial_is_the_uppercased_first_letter() {
        assert_eq!(initial("sam"), "S");
        assert_eq!(initial("élan"), "É");
        assert_eq!(initial(""), "");
    }
}
