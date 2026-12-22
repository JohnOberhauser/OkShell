//! Asks the user about Bluetooth pairing: comparing or entering codes, and
//! whether a device may pair or connect.
//!
//! Separate from the Bluetooth menu, since devices can start pairing too.

use gtk4_layer_shell::{KeyboardMode, Layer, LayerShell};
use okshell_common::{WatcherToken, watch, watch_cancellable};
use okshell_i18n::t;
use okshell_services::bluetooth_devices::{
    accept_request, is_valid_code, reject_request, request_device,
};
use okshell_services::bluetooth_service;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::error;
use wayle_bluetooth::core::device::Device;
use wayle_bluetooth::types::agent::PairingRequest;

/// A connecting device asks once per service it uses (audio, remote control,
/// ...). Allowing the first also allows the others that follow within this.
const ALLOW_SERVICES_FOR: Duration = Duration::from_secs(30);

pub struct PairingDialogModel {
    /// What's being asked. The dialog shows while there is something.
    request: Option<PairingRequest>,
    device_name: String,
    /// The device last allowed to connect, and when.
    allowed: Option<(Arc<Device>, Instant)>,
    invalid_code: bool,
    device_token: WatcherToken,
}

#[derive(Debug)]
pub enum PairingDialogInput {
    Accept,
    Reject,
}

#[derive(Debug)]
pub enum PairingDialogCommandOutput {
    RequestChanged,
    /// The device a code is shown for was paired or disconnected.
    DeviceChanged,
}

#[relm4::component(pub)]
impl Component for PairingDialogModel {
    type Init = ();
    type Input = PairingDialogInput;
    type Output = ();
    type CommandOutput = PairingDialogCommandOutput;

    view! {
        #[root]
        gtk::Window {
            set_css_classes: &["polkit-window", "window-opacity"],
            set_visible: false,

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_margin_all: 20,
                set_spacing: 20,

                gtk::Image {
                    add_css_class: "polkit-icon",
                    set_valign: gtk::Align::Start,
                    set_icon_name: Some("bluetooth-active-symbolic"),
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 12,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-large-bold",
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        #[watch]
                        set_label: &model.title(),
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        #[watch]
                        set_label: &model.description(),
                    },

                    gtk::Label {
                        set_css_classes: &["label-xl-bold", "bluetooth-pairing-code"],
                        #[watch]
                        set_visible: model.shown_code().is_some(),
                        #[watch]
                        set_label: &model.shown_code().unwrap_or_default(),
                    },

                    #[name = "code_entry"]
                    gtk::Entry {
                        add_css_class: "ok-entry",
                        set_hexpand: true,
                        #[watch]
                        set_visible: model.asks_for_code(),
                        connect_activate => PairingDialogInput::Accept,
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold-error",
                        set_halign: gtk::Align::Start,
                        set_label: &t!("bluetooth-pairing-invalid-code"),
                        #[watch]
                        set_visible: model.invalid_code,
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_halign: gtk::Align::End,
                        set_spacing: 8,

                        gtk::Button {
                            set_css_classes: &["label-medium", "ok-button-surface"],
                            set_label: &t!("common-cancel"),
                            connect_clicked => PairingDialogInput::Reject,
                        },

                        gtk::Button {
                            set_css_classes: &["label-medium", "ok-button-primary"],
                            #[watch]
                            set_visible: !model.only_shows_code(),
                            #[watch]
                            set_label: &model.accept_label(),
                            connect_clicked => PairingDialogInput::Accept,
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
        root.init_layer_shell();
        root.set_namespace(Some("okshell-dialog"));
        // Above the menus, one of which is usually open while pairing.
        root.set_layer(Layer::Overlay);
        root.set_exclusive_zone(-1);
        root.set_default_size(500, -1);

        let escape_sender = sender.clone();
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gtk::gdk::Key::Escape {
                escape_sender.input(PairingDialogInput::Reject);
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        root.add_controller(keys);

        let bluetooth = bluetooth_service();
        watch!(sender, [bluetooth.pairing_request.watch()], |out| {
            let _ = out.send(PairingDialogCommandOutput::RequestChanged);
        });

        let model = PairingDialogModel {
            request: None,
            device_name: String::new(),
            allowed: None,
            invalid_code: false,
            device_token: WatcherToken::new(),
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
        let Some(request) = self.request.clone() else {
            return;
        };
        match message {
            PairingDialogInput::Accept => {
                let code = widgets.code_entry.text().trim().to_string();
                if self.only_shows_code() {
                    // Nothing to accept.
                } else if self.asks_for_code() && !is_valid_code(&request, &code) {
                    self.invalid_code = true;
                } else {
                    if matches!(request, PairingRequest::RequestServiceAuthorization { .. }) {
                        self.allowed = find_device(&request).map(|d| (d, Instant::now()));
                    }
                    accept(request, code);
                }
            }
            PairingDialogInput::Reject => {
                tokio::spawn(async move { reject_request(&request).await });
            }
        }

        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            PairingDialogCommandOutput::RequestChanged => {
                let request = bluetooth_service().pairing_request.get();
                if request == self.request {
                    return;
                }
                if let Some(request) = &request
                    && self.already_allowed(request)
                {
                    accept(request.clone(), String::new());
                    return;
                }
                self.show(request, widgets, root, &sender);
            }
            PairingDialogCommandOutput::DeviceChanged => {
                if self.only_shows_code()
                    && self
                        .request
                        .as_ref()
                        .and_then(find_device)
                        .is_none_or(|device| device.paired.get())
                {
                    // Done. Nothing else takes the code away again.
                    tokio::spawn(async { bluetooth_service().cancel_pending_request().await });
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl PairingDialogModel {
    fn show(
        &mut self,
        request: Option<PairingRequest>,
        widgets: &<Self as Component>::Widgets,
        root: &gtk::Window,
        sender: &ComponentSender<Self>,
    ) {
        self.request = request;
        self.invalid_code = false;
        widgets.code_entry.set_text("");
        let token = self.device_token.reset();

        let Some(request) = &self.request else {
            root.set_visible(false);
            return;
        };

        let device = find_device(request);
        self.device_name = device
            .as_ref()
            .map(|device| device.alias.get())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| t!("bluetooth-pairing-unknown-device"));

        if self.only_shows_code()
            && let Some(device) = device
        {
            watch_cancellable!(
                sender,
                token,
                [device.paired.watch(), bluetooth_service().devices.watch()],
                |out| {
                    let _ = out.send(PairingDialogCommandOutput::DeviceChanged);
                }
            );
        }

        // Another device can make this appear at any time, so only take over
        // the keyboard when there's something to type.
        root.set_keyboard_mode(if self.asks_for_code() {
            KeyboardMode::Exclusive
        } else {
            KeyboardMode::OnDemand
        });
        root.set_visible(true);
        if self.asks_for_code() {
            widgets.code_entry.grab_focus();
        }
    }

    fn already_allowed(&self, request: &PairingRequest) -> bool {
        matches!(request, PairingRequest::RequestServiceAuthorization { .. })
            && self.allowed.as_ref().is_some_and(|(device, when)| {
                device.object_path == *request_device(request)
                    && when.elapsed() < ALLOW_SERVICES_FOR
            })
    }

    fn title(&self) -> String {
        let name = self.device_name.as_str();
        match &self.request {
            Some(PairingRequest::RequestServiceAuthorization { .. }) => {
                t!("bluetooth-pairing-allow-title", name = name)
            }
            _ => t!("bluetooth-pairing-title", name = name),
        }
    }

    fn description(&self) -> String {
        match &self.request {
            Some(PairingRequest::RequestConfirmation { .. }) => t!("bluetooth-pairing-compare"),
            Some(PairingRequest::RequestAuthorization { .. }) => t!("bluetooth-pairing-authorize"),
            Some(PairingRequest::RequestServiceAuthorization { .. }) => {
                t!("bluetooth-pairing-allow")
            }
            Some(PairingRequest::RequestPinCode { .. } | PairingRequest::RequestPasskey { .. }) => {
                t!("bluetooth-pairing-enter")
            }
            Some(PairingRequest::DisplayPinCode { .. } | PairingRequest::DisplayPasskey { .. }) => {
                t!("bluetooth-pairing-type-on-device")
            }
            None => String::new(),
        }
    }

    fn accept_label(&self) -> String {
        match &self.request {
            Some(PairingRequest::RequestServiceAuthorization { .. }) => {
                t!("bluetooth-pairing-allow-button")
            }
            _ => t!("bluetooth-pair"),
        }
    }

    fn shown_code(&self) -> Option<String> {
        match self.request.as_ref()? {
            PairingRequest::DisplayPinCode { pincode, .. } => Some(pincode.clone()),
            PairingRequest::DisplayPasskey { passkey, .. }
            | PairingRequest::RequestConfirmation { passkey, .. } => Some(format!("{passkey:06}")),
            _ => None,
        }
    }

    fn asks_for_code(&self) -> bool {
        matches!(
            self.request,
            Some(PairingRequest::RequestPinCode { .. } | PairingRequest::RequestPasskey { .. })
        )
    }

    fn only_shows_code(&self) -> bool {
        matches!(
            self.request,
            Some(PairingRequest::DisplayPinCode { .. } | PairingRequest::DisplayPasskey { .. })
        )
    }
}

fn accept(request: PairingRequest, code: String) {
    tokio::spawn(async move {
        if let Err(e) = accept_request(&request, code).await {
            error!(error = %e, "cannot answer Bluetooth pairing request");
        }
    });
}

fn find_device(request: &PairingRequest) -> Option<Arc<Device>> {
    let path = request_device(request);
    bluetooth_service()
        .devices
        .get()
        .into_iter()
        .find(|device| device.object_path == *path)
}
