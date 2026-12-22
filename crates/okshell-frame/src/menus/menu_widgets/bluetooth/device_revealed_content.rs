use okshell_common::WatcherToken;
use okshell_i18n::t;
use okshell_services::bluetooth_devices::{BluetoothFailure, connect_device, pair_device};
use okshell_utils::bluetooth::spawn_bluetooth_device_watcher;
use relm4::gtk::Justification;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use wayle_bluetooth::core::device::Device;

pub(crate) struct DeviceRevealedContentModel {
    device: Arc<Device>,
    paired: bool,
    connected: bool,
    is_pairing: bool,
    is_forgetting: bool,
    is_connecting: bool,
    is_disconnecting: bool,
    /// Why the last action failed.
    error: Option<String>,
    device_watcher_token: WatcherToken,
}

#[derive(Debug)]
pub(crate) enum DeviceRevealedContentInput {
    PairClicked,
    ForgetClicked,
    ConnectClicked,
    DisconnectClicked,
    UpdateState,
    ParentRevealed(bool),
}

#[derive(Debug)]
pub(crate) enum DeviceRevealedContentOutput {}

pub(crate) struct DeviceRevealedContentInit {
    pub device: Arc<Device>,
}

#[derive(Debug)]
pub(crate) enum DeviceRevealedContentCommandOutput {
    DeviceUpdated,
    Paired(Result<(), BluetoothFailure>),
    Connected(Result<(), BluetoothFailure>),
    /// Whether it worked.
    Disconnected(bool),
    Forgotten(bool),
}

#[relm4::component(pub)]
impl Component for DeviceRevealedContentModel {
    type CommandOutput = DeviceRevealedContentCommandOutput;
    type Input = DeviceRevealedContentInput;
    type Output = DeviceRevealedContentOutput;
    type Init = DeviceRevealedContentInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

            gtk::Label {
                add_css_class: "label-medium-bold-error",
                set_wrap: true,
                set_justify: Justification::Center,
                #[watch]
                set_visible: model.error.is_some(),
                #[watch]
                set_label: model.error.as_deref().unwrap_or_default(),
            },

            gtk::Button {
                add_css_class: "ok-button-primary",
                #[watch]
                set_visible: model.paired && !model.connected,
                #[watch]
                set_sensitive: !model.is_connecting,
                set_hexpand: true,
                connect_clicked[sender] => move |_| {
                    sender.input(DeviceRevealedContentInput::ConnectClicked);
                },

                gtk::Label {
                    add_css_class: "label-medium-bold-primary",
                    #[watch]
                    set_label: &if model.is_connecting {
                        t!("bluetooth-connecting")
                    } else {
                        t!("common-connect")
                    },
                    set_hexpand: true,
                    set_justify: Justification::Center,
                }
            },

            gtk::Button {
                add_css_class: "ok-button-primary",
                #[watch]
                set_visible: model.paired && model.connected,
                #[watch]
                set_sensitive: !model.is_disconnecting,
                set_hexpand: true,
                connect_clicked[sender] => move |_| {
                    sender.input(DeviceRevealedContentInput::DisconnectClicked);
                },

                gtk::Label {
                    add_css_class: "label-medium-bold-primary",
                    #[watch]
                    set_label: &if model.is_disconnecting {
                        t!("bluetooth-disconnecting")
                    } else {
                        t!("common-disconnect")
                    },
                    set_hexpand: true,
                    set_justify: Justification::Center,
                }
            },

            gtk::Button {
                add_css_class: "ok-button-primary",
                #[watch]
                set_visible: !model.paired,
                #[watch]
                set_sensitive: !model.is_pairing,
                set_hexpand: true,
                connect_clicked[sender] => move |_| {
                    sender.input(DeviceRevealedContentInput::PairClicked);
                },

                gtk::Label {
                    add_css_class: "label-medium-bold-primary",
                    #[watch]
                    set_label: &if model.is_pairing {
                        t!("bluetooth-pairing")
                    } else {
                        t!("bluetooth-pair")
                    },
                    set_hexpand: true,
                    set_justify: Justification::Center,
                }
            },

            gtk::Button {
                add_css_class: "ok-button-primary",
                #[watch]
                set_visible: model.paired,
                #[watch]
                set_sensitive: !model.is_forgetting,
                set_hexpand: true,
                connect_clicked[sender] => move |_| {
                    sender.input(DeviceRevealedContentInput::ForgetClicked);
                },

                gtk::Label {
                    add_css_class: "label-medium-bold-primary",
                    #[watch]
                    set_label: &if model.is_forgetting {
                        t!("bluetooth-forgetting")
                    } else {
                        t!("bluetooth-forget")
                    },
                    set_hexpand: true,
                    set_justify: Justification::Center,
                }
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut device_watcher_token = WatcherToken::new();

        let token = device_watcher_token.reset();

        spawn_bluetooth_device_watcher(&params.device, token, &sender, || {
            DeviceRevealedContentCommandOutput::DeviceUpdated
        });

        let device = params.device.clone();
        let model = DeviceRevealedContentModel {
            device,
            paired: params.device.paired.get(),
            connected: params.device.connected.get(),
            is_pairing: false,
            is_forgetting: false,
            is_connecting: false,
            is_disconnecting: false,
            error: None,
            device_watcher_token,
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
        match message {
            DeviceRevealedContentInput::PairClicked => {
                let device = self.device.clone();
                self.is_pairing = true;
                self.error = None;
                sender.oneshot_command(async move {
                    DeviceRevealedContentCommandOutput::Paired(pair_device(&device).await)
                });
            }
            DeviceRevealedContentInput::ForgetClicked => {
                let device = self.device.clone();
                self.is_forgetting = true;
                self.error = None;
                sender.oneshot_command(async move {
                    DeviceRevealedContentCommandOutput::Forgotten(device.forget().await.is_ok())
                });
            }
            DeviceRevealedContentInput::ConnectClicked => {
                let device = self.device.clone();
                self.is_connecting = true;
                self.error = None;
                sender.oneshot_command(async move {
                    DeviceRevealedContentCommandOutput::Connected(connect_device(&device).await)
                });
            }
            DeviceRevealedContentInput::DisconnectClicked => {
                let device = self.device.clone();
                self.is_disconnecting = true;
                self.error = None;
                sender.oneshot_command(async move {
                    DeviceRevealedContentCommandOutput::Disconnected(
                        device.disconnect().await.is_ok(),
                    )
                });
            }
            DeviceRevealedContentInput::UpdateState => {
                self.paired = self.device.paired.get();
                self.connected = self.device.connected.get();
            }
            DeviceRevealedContentInput::ParentRevealed(revealed) => {
                let token = self.device_watcher_token.reset();

                if revealed {
                    spawn_bluetooth_device_watcher(&self.device, token, &sender, || {
                        DeviceRevealedContentCommandOutput::DeviceUpdated
                    });
                } else {
                    self.error = None;
                }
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
            DeviceRevealedContentCommandOutput::DeviceUpdated => {
                sender.input(DeviceRevealedContentInput::UpdateState);
            }
            DeviceRevealedContentCommandOutput::Paired(result) => {
                self.is_pairing = false;
                self.error = result.err().map(|failure| match failure {
                    BluetoothFailure::Canceled => t!("bluetooth-error-pairing-canceled"),
                    BluetoothFailure::Refused => t!("bluetooth-error-pairing-refused"),
                    BluetoothFailure::NoResponse => t!("bluetooth-error-no-response"),
                    BluetoothFailure::Other => t!("bluetooth-error-pairing"),
                });
            }
            DeviceRevealedContentCommandOutput::Connected(result) => {
                self.is_connecting = false;
                self.error = result.err().map(|failure| match failure {
                    BluetoothFailure::Refused => t!("bluetooth-error-connecting-refused"),
                    BluetoothFailure::NoResponse => t!("bluetooth-error-no-response"),
                    BluetoothFailure::Canceled | BluetoothFailure::Other => {
                        t!("bluetooth-error-connecting")
                    }
                });
            }
            DeviceRevealedContentCommandOutput::Disconnected(done) => {
                self.is_disconnecting = false;
                self.error = (!done).then(|| t!("bluetooth-error-disconnecting"));
            }
            DeviceRevealedContentCommandOutput::Forgotten(done) => {
                self.is_forgetting = false;
                self.error = (!done).then(|| t!("bluetooth-error-forgetting"));
            }
        }

        self.update_view(widgets, sender);
    }
}
