//! User page: the current user's picture and full name.
//!
//! Like the network page, this changes the system rather than OkShell's config.

use crate::settings_clamp::SettingsClamp;
use okshell_common::avatar::{Avatar, save_avatar};
use okshell_common::watch;
use okshell_i18n::t;
use okshell_services::{UserInfo, user_service};
use relm4::gtk::prelude::*;
use relm4::gtk::{gdk_pixbuf, gio, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::path::{Path, PathBuf};
use tracing::error;

const AVATAR_SIZE: i32 = 64;

pub(crate) struct UserSettingsModel {
    avatar: Avatar,
    available: bool,
    can_remove: bool,
    real_name: String,
    /// The name just saved, until the entry is edited to something else.
    saved_name: Option<String>,
    failed: bool,
}

#[derive(Debug)]
pub(crate) enum UserSettingsInput {
    ChoosePicture,
    PictureChosen(PathBuf),
    RemovePicture,
    NameEdited,
    SaveName,
}

#[derive(Debug)]
pub(crate) enum UserSettingsCommandOutput {
    UserChanged(UserInfo),
    /// Whether a change worked.
    Done(bool),
    NameSaved(String),
}

#[relm4::component(pub)]
impl Component for UserSettingsModel {
    type CommandOutput = UserSettingsCommandOutput;
    type Input = UserSettingsInput;
    type Output = ();
    type Init = ();

    view! {
        #[root]
        gtk::ScrolledWindow {
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_propagate_natural_height: false,
            set_propagate_natural_width: false,
            set_hexpand: true,
            set_vexpand: true,

            SettingsClamp::new(720) {
                set_hexpand: true,

                #[wrap(Some)]
                set_child = &gtk::Box {
                    add_css_class: "settings-page",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 24,

                    gtk::Label {
                        set_css_classes: &["label-xl-bold", "settings-page-title"],
                        set_label: &t!("user-settings-title"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Label {
                        set_css_classes: &["label-small", "settings-error"],
                        set_label: &t!("user-settings-unavailable"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_visible: !model.available,
                    },

                    gtk::Label {
                        set_css_classes: &["label-small", "settings-error"],
                        set_label: &t!("user-settings-failed"),
                        set_halign: gtk::Align::Start,
                        #[watch]
                        set_visible: model.failed,
                    },

                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,
                        set_sensitive: model.available,

                        gtk::Box {
                            add_css_class: "settings-row",
                            set_orientation: gtk::Orientation::Horizontal,
                            set_spacing: 16,

                            model.avatar.widget().clone() {},

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: true,
                                set_valign: gtk::Align::Center,

                                gtk::Label {
                                    set_css_classes: &["label-medium", "settings-row-title"],
                                    set_label: &t!("user-settings-picture"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("user-settings-picture-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Button {
                                set_css_classes: &["label-medium", "ok-button-surface"],
                                set_label: &t!("user-settings-picture-remove"),
                                set_valign: gtk::Align::Center,
                                #[watch]
                                set_visible: model.can_remove,
                                connect_clicked => UserSettingsInput::RemovePicture,
                            },
                            gtk::Button {
                                set_css_classes: &["label-medium", "ok-button-primary"],
                                set_label: &t!("user-settings-picture-choose"),
                                set_valign: gtk::Align::Center,
                                connect_clicked => UserSettingsInput::ChoosePicture,
                            },
                        },

                        gtk::Box {
                            add_css_class: "settings-row",
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 8,

                            gtk::Label {
                                set_css_classes: &["label-medium", "settings-row-title"],
                                set_label: &t!("user-settings-name"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!(
                                    "user-settings-name-description",
                                    username = user_service().info().username
                                ),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 8,

                                #[name = "name_entry"]
                                gtk::Entry {
                                    add_css_class: "ok-entry-with-border",
                                    set_hexpand: true,
                                    connect_changed => UserSettingsInput::NameEdited,
                                    connect_activate => UserSettingsInput::SaveName,
                                },
                                gtk::Button {
                                    set_css_classes: &["label-medium", "ok-button-primary"],
                                    #[watch]
                                    set_label: &if model.saved_name.is_some() {
                                        t!("user-settings-saved")
                                    } else {
                                        t!("user-settings-save")
                                    },
                                    set_valign: gtk::Align::Center,
                                    connect_clicked => UserSettingsInput::SaveName,
                                },
                            },
                        },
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
        // Yields the current user first, which fills in the page.
        watch!(sender, [service.watch()], |out| {
            let _ = out.send(UserSettingsCommandOutput::UserChanged(
                user_service().info(),
            ));
        });

        let model = UserSettingsModel {
            avatar: Avatar::new(AVATAR_SIZE, "label-xxl-bold"),
            available: service.available(),
            can_remove: false,
            real_name: String::new(),
            saved_name: None,
            failed: false,
        };
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        self.failed = false;
        match message {
            UserSettingsInput::ChoosePicture => choose_picture(root, &sender),
            UserSettingsInput::PictureChosen(path) => {
                sender.oneshot_command(async move { done(set_picture(path).await) });
            }
            UserSettingsInput::RemovePicture => {
                sender.oneshot_command(async move {
                    done(user_service().set_avatar(None).await.map_err(Into::into))
                });
            }
            UserSettingsInput::NameEdited => {
                // Also fires when the entry is filled in from code.
                if self.saved_name.as_deref() != Some(widgets.name_entry.text().trim()) {
                    self.saved_name = None;
                }
            }
            UserSettingsInput::SaveName => {
                self.saved_name = None;
                let name = widgets.name_entry.text().trim().to_string();
                sender.oneshot_command(async move {
                    match user_service().set_real_name(&name).await {
                        Ok(()) => UserSettingsCommandOutput::NameSaved(name),
                        Err(err) => done(Err(err.into())),
                    }
                });
            }
        }

        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            UserSettingsCommandOutput::UserChanged(info) => {
                self.avatar
                    .set_user(info.display_name(), info.avatar.clone());
                self.can_remove = info.has_removable_avatar();
                let real_name = info.real_name.unwrap_or_default();
                // Only when it changed, to keep what's being typed.
                if real_name != self.real_name {
                    widgets.name_entry.set_text(&real_name);
                    self.real_name = real_name;
                }
            }
            UserSettingsCommandOutput::Done(worked) => self.failed = !worked,
            UserSettingsCommandOutput::NameSaved(name) => {
                // Unless it was edited again while saving.
                if widgets.name_entry.text().trim() == name {
                    self.saved_name = Some(name);
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

type BoxError = Box<dyn std::error::Error + Send + Sync>;

fn done(result: Result<(), BoxError>) -> UserSettingsCommandOutput {
    if let Err(err) = &result {
        error!(error = %err, "cannot change the user");
    }
    UserSettingsCommandOutput::Done(result.is_ok())
}

fn choose_picture(root: &gtk::ScrolledWindow, sender: &ComponentSender<UserSettingsModel>) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&t!("user-settings-picture-filter")));
    for format in gdk_pixbuf::Pixbuf::formats() {
        for mime_type in format.mime_types() {
            filter.add_mime_type(&mime_type);
        }
    }
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);

    let dialog = gtk::FileDialog::builder()
        .title(t!("user-settings-picture-dialog-title"))
        .modal(true)
        .filters(&filters)
        .build();

    let window = root.root().and_downcast::<gtk::Window>();
    let sender = sender.clone();
    dialog.open(window.as_ref(), gio::Cancellable::NONE, move |result| {
        if let Ok(file) = result
            && let Some(path) = file.path()
        {
            // The settings window may have closed in the meantime.
            let _ = sender
                .input_sender()
                .send(UserSettingsInput::PictureChosen(path));
        }
    });
}

/// AccountsService wants a PNG and login screens expect a small square, so it
/// gets a converted copy.
async fn set_picture(source: PathBuf) -> Result<(), BoxError> {
    let converted = glib::user_cache_dir().join("okshell").join("avatar.png");
    let dest = converted.clone();
    tokio::task::spawn_blocking(move || save_avatar(&source, &dest)).await??;

    let result = user_service().set_avatar(Some(&converted)).await;
    remove_converted(&converted);
    Ok(result?)
}

/// AccountsService keeps its own copy.
fn remove_converted(path: &Path) {
    if let Err(err) = std::fs::remove_file(path) {
        error!(error = %err, "cannot remove the converted avatar");
    }
}
