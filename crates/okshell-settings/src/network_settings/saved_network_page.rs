//! One saved network or WireGuard connection: auto-connect, password, forget.

use okshell_i18n::t;
use okshell_services::network_profiles::{
    ProfileDetails, forget_profile, profile_details, set_profile_autoconnect, set_profile_password,
};
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tracing::error;
use wayle_network::core::settings_connection::ConnectionSettings;

pub(crate) struct SavedNetworkPageModel {
    profile: ConnectionSettings,
    /// `None` until loaded.
    details: Option<ProfileDetails>,
    show_password: bool,
    saving_password: bool,
    password_saved: bool,
    confirming_forget: bool,
    error: Option<String>,
}

#[derive(Debug)]
pub(crate) enum SavedNetworkPageInput {
    AutoconnectToggled(bool),
    TogglePasswordVisibility,
    PasswordEdited,
    SavePassword,
    ForgetClicked,
    ForgetCanceled,
    ForgetConfirmed,
}

#[derive(Debug)]
pub(crate) enum SavedNetworkPageCommandOutput {
    Loaded(Option<ProfileDetails>),
    /// The value it was set to, and whether that worked.
    AutoconnectSaved(bool, bool),
    PasswordSaved(bool),
    /// On success the page closes, since the network is gone from the list.
    Forgotten(bool),
}

#[relm4::component(pub)]
impl Component for SavedNetworkPageModel {
    type CommandOutput = SavedNetworkPageCommandOutput;
    type Input = SavedNetworkPageInput;
    type Output = ();
    type Init = ConnectionSettings;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 24,

            gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,
                #[watch]
                set_sensitive: model.details.is_some(),

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 16,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_hexpand: true,
                        set_valign: gtk::Align::Center,

                        gtk::Label {
                            set_css_classes: &["label-medium", "settings-row-title"],
                            set_label: &t!("network-settings-autoconnect"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!("network-settings-autoconnect-description"),
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                        },
                    },

                    gtk::Switch {
                        set_valign: gtk::Align::Center,
                        #[watch]
                        #[block_signal(autoconnect_handler)]
                        set_active: model.details.is_some_and(|details| details.autoconnect),
                        connect_state_set[sender] => move |_, enabled| {
                            sender.input(SavedNetworkPageInput::AutoconnectToggled(enabled));
                            glib::Propagation::Proceed
                        } @autoconnect_handler,
                    },
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,
                    #[watch]
                    set_visible: model.details.is_some_and(|details| details.has_password),

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("network-settings-change-password"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 8,

                        #[name = "password_entry"]
                        gtk::Entry {
                            add_css_class: "ok-entry-with-border",
                            set_hexpand: true,
                            set_placeholder_text: Some(&t!("network-settings-new-password")),
                            #[watch]
                            set_visibility: model.show_password,
                            #[watch]
                            set_icon_from_icon_name: (
                                gtk::EntryIconPosition::Secondary,
                                Some(if model.show_password { "eye-symbolic" } else { "eye-off-symbolic" }),
                            ),
                            set_icon_activatable: (gtk::EntryIconPosition::Secondary, true),
                            connect_icon_press[sender] => move |_, _| {
                                sender.input(SavedNetworkPageInput::TogglePasswordVisibility);
                            },
                            connect_changed => SavedNetworkPageInput::PasswordEdited,
                            connect_activate => SavedNetworkPageInput::SavePassword,
                        },

                        gtk::Button {
                            set_css_classes: &["label-medium", "ok-button-primary"],
                            set_label: &t!("network-settings-save-password"),
                            set_valign: gtk::Align::Center,
                            #[watch]
                            set_sensitive: !model.saving_password,
                            connect_clicked => SavedNetworkPageInput::SavePassword,
                        },
                    },

                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("network-settings-password-saved"),
                        set_halign: gtk::Align::Start,
                        #[watch]
                        set_visible: model.password_saved,
                    },
                },
            },

            gtk::Label {
                set_css_classes: &["label-small", "settings-error"],
                set_halign: gtk::Align::Start,
                set_xalign: 0.0,
                set_wrap: true,
                #[watch]
                set_visible: model.error.is_some(),
                #[watch]
                set_label: model.error.as_deref().unwrap_or_default(),
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-medium", "settings-row-title"],
                    set_label: &t!("network-settings-forget-confirm"),
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    set_wrap: true,
                    #[watch]
                    set_visible: model.confirming_forget,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                    set_label: &t!("common-cancel"),
                    #[watch]
                    set_visible: model.confirming_forget,
                    connect_clicked => SavedNetworkPageInput::ForgetCanceled,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-primary"],
                    set_label: &t!("network-settings-forget"),
                    #[watch]
                    set_visible: model.confirming_forget,
                    connect_clicked => SavedNetworkPageInput::ForgetConfirmed,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                    set_label: &t!("network-settings-forget"),
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    #[watch]
                    set_visible: !model.confirming_forget,
                    connect_clicked => SavedNetworkPageInput::ForgetClicked,
                },
            },
        }
    }

    fn init(
        profile: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let loading = profile.clone();
        sender.oneshot_command(async move {
            let details = profile_details(&loading).await;
            if let Err(e) = &details {
                error!(error = %e, "cannot read network profile");
            }
            SavedNetworkPageCommandOutput::Loaded(details.ok())
        });

        let model = SavedNetworkPageModel {
            profile,
            details: None,
            show_password: false,
            saving_password: false,
            password_saved: false,
            confirming_forget: false,
            error: None,
        };
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        let profile = self.profile.clone();
        match message {
            SavedNetworkPageInput::AutoconnectToggled(enabled) => {
                if let Some(details) = &mut self.details {
                    details.autoconnect = enabled;
                }
                self.error = None;
                sender.oneshot_command(async move {
                    let result = set_profile_autoconnect(&profile, enabled).await;
                    if let Err(e) = &result {
                        error!(error = %e, "cannot change auto-connect");
                    }
                    SavedNetworkPageCommandOutput::AutoconnectSaved(enabled, result.is_ok())
                });
            }
            SavedNetworkPageInput::TogglePasswordVisibility => {
                self.show_password = !self.show_password;
            }
            SavedNetworkPageInput::PasswordEdited => {
                // Clearing the entry after saving also ends up here.
                if !widgets.password_entry.text().is_empty() {
                    self.password_saved = false;
                }
            }
            SavedNetworkPageInput::SavePassword => {
                let password = widgets.password_entry.text().to_string();
                if !password.is_empty() && !self.saving_password {
                    self.saving_password = true;
                    self.password_saved = false;
                    self.error = None;
                    sender.oneshot_command(async move {
                        let result = set_profile_password(&profile, password).await;
                        if let Err(e) = &result {
                            error!(error = %e, "cannot change network password");
                        }
                        SavedNetworkPageCommandOutput::PasswordSaved(result.is_ok())
                    });
                }
            }
            SavedNetworkPageInput::ForgetClicked => self.confirming_forget = true,
            SavedNetworkPageInput::ForgetCanceled => self.confirming_forget = false,
            SavedNetworkPageInput::ForgetConfirmed => {
                self.confirming_forget = false;
                self.error = None;
                sender.oneshot_command(async move {
                    let result = forget_profile(&profile).await;
                    if let Err(e) = &result {
                        error!(error = %e, "cannot delete network profile");
                    }
                    SavedNetworkPageCommandOutput::Forgotten(result.is_ok())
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
            SavedNetworkPageCommandOutput::Loaded(details) => {
                if details.is_none() {
                    self.error = Some(t!("network-settings-load-failed"));
                }
                self.details = details;
            }
            SavedNetworkPageCommandOutput::AutoconnectSaved(enabled, saved) => {
                if !saved {
                    self.error = Some(t!("network-settings-save-failed"));
                    if let Some(details) = &mut self.details {
                        details.autoconnect = !enabled;
                    }
                }
            }
            SavedNetworkPageCommandOutput::PasswordSaved(saved) => {
                self.saving_password = false;
                self.password_saved = saved;
                if saved {
                    widgets.password_entry.set_text("");
                } else {
                    self.error = Some(t!("network-settings-password-failed"));
                }
            }
            SavedNetworkPageCommandOutput::Forgotten(forgotten) => {
                if !forgotten {
                    self.error = Some(t!("network-settings-forget-failed"));
                }
            }
        }

        self.update_view(widgets, sender);
    }
}
