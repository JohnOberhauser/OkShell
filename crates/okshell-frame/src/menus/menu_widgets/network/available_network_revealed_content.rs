use okshell_i18n::t;
use okshell_services::network_profiles::connect_wifi;
use okshell_services::network_service;
use okshell_utils::key_mode::wire_entry_focus;
use relm4::gtk::Justification;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use tracing::warn;
use wayle_network::core::access_point::{AccessPoint, SecurityType};

#[derive(Debug, Clone)]
pub(crate) struct AvailableNetworkRevealedContentModel {
    access_point: Arc<AccessPoint>,
    connecting: bool,
    error: bool,
    show_password: bool,
    /// Shown for new networks, and for saved ones once connecting fails, in
    /// case their password changed.
    show_password_entry: bool,
}

#[derive(Debug)]
pub(crate) enum AvailableNetworkRevealedContentInput {
    Connect,
    TogglePasswordVisibility,
    Reset,
}

#[derive(Debug)]
pub(crate) enum AvailableNetworkRevealedContentOutput {}

pub(crate) struct AvailableNetworkRevealedContentInit {
    pub access_point: Arc<AccessPoint>,
}

#[derive(Debug)]
pub(crate) enum AvailableNetworkRevealedContentCommandOutput {
    /// Whether connecting succeeded.
    ConnectFinished(bool),
}

#[relm4::component(pub)]
impl Component for AvailableNetworkRevealedContentModel {
    type CommandOutput = AvailableNetworkRevealedContentCommandOutput;
    type Input = AvailableNetworkRevealedContentInput;
    type Output = AvailableNetworkRevealedContentOutput;
    type Init = AvailableNetworkRevealedContentInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

            #[name = "password_entry"]
            gtk::Entry {
                add_css_class: "ok-entry-with-border",
                set_placeholder_text: Some(&t!("network-password")),
                #[watch]
                set_visible: model.show_password_entry,
                #[watch]
                set_visibility: model.show_password,
                #[watch]
                set_icon_from_icon_name: (
                    gtk::EntryIconPosition::Secondary,
                    Some(
                        if model.show_password {
                            "eye-symbolic"
                        } else {
                            "eye-off-symbolic"
                        }
                    )
                ),
                set_icon_activatable: (gtk::EntryIconPosition::Secondary, true),
                connect_icon_press[sender] => move |_, pos| {
                    if pos == gtk::EntryIconPosition::Secondary {
                        sender.input(AvailableNetworkRevealedContentInput::TogglePasswordVisibility);
                    }
                },
                connect_activate[sender] => move |_| {
                    sender.input(AvailableNetworkRevealedContentInput::Connect);
                },
            },

            gtk::Label {
                add_css_class: "label-medium-bold-error",
                set_label: &t!("network-error-connecting"),
                #[watch]
                set_visible: model.error,
            },

            gtk::Button {
                add_css_class: "ok-button-primary",
                set_sensitive: !model.connecting,
                set_hexpand: true,
                connect_clicked[sender] => move |_| {
                    sender.input(AvailableNetworkRevealedContentInput::Connect);
                },

                gtk::Label {
                    add_css_class: "label-medium-bold-primary",
                    set_label: &t!("common-connect"),
                    set_hexpand: true,
                    set_justify: Justification::Center,
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let show_password_entry =
            has_security(&params.access_point) && !is_saved(&params.access_point);

        let model = AvailableNetworkRevealedContentModel {
            access_point: params.access_point,
            connecting: false,
            error: false,
            show_password: false,
            show_password_entry,
        };

        let widgets = view_output!();

        wire_entry_focus(&widgets.password_entry);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            AvailableNetworkRevealedContentInput::Connect => {
                if self.connecting {
                    return;
                }
                let text = widgets.password_entry.text().to_string();
                // Left empty for a saved network, try the saved password again.
                let password = if !self.show_password_entry
                    || (text.is_empty() && is_saved(&self.access_point))
                {
                    None
                } else {
                    Some(text)
                };
                let access_point = self.access_point.clone();
                self.connecting = true;
                self.error = false;
                sender.oneshot_command(async move {
                    let result = connect_wifi(&access_point, password).await;
                    if let Err(e) = &result {
                        warn!(error = %e, "cannot connect to Wi-Fi network");
                    }
                    AvailableNetworkRevealedContentCommandOutput::ConnectFinished(result.is_ok())
                });
            }
            AvailableNetworkRevealedContentInput::TogglePasswordVisibility => {
                self.show_password = !self.show_password;
            }
            AvailableNetworkRevealedContentInput::Reset => {
                self.connecting = false;
                self.error = false;
                self.show_password = false;
                widgets.password_entry.set_text("");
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
            AvailableNetworkRevealedContentCommandOutput::ConnectFinished(connected) => {
                self.connecting = false;
                self.error = !connected;
                self.show_password_entry = has_security(&self.access_point)
                    && (!connected || !is_saved(&self.access_point));
                widgets.password_entry.set_text("");
            }
        }

        self.update_view(widgets, sender);
    }
}

fn has_security(access_point: &AccessPoint) -> bool {
    access_point.security.get() != SecurityType::None
}

fn is_saved(access_point: &AccessPoint) -> bool {
    !network_service()
        .settings
        .connections_for_ssid(&access_point.ssid.get())
        .is_empty()
}
