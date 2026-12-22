//! The default output or input: which one it is, volume, balance, connector.

use crate::rows::{control_row, dim_label};
use crate::sound_settings::controls::{Choice, Slider, VolumeControl, apply};
use okshell_common::{WatcherToken, watch, watch_cancellable};
use okshell_i18n::t;
use okshell_services::audio_devices::{AudioDevice, AudioDirection};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

pub(super) struct DeviceGroupModel {
    direction: AudioDirection,
    devices: Vec<AudioDevice>,
    current: Option<AudioDevice>,
    ports: Vec<String>,
    device: Choice,
    volume: VolumeControl,
    volume_row: gtk::Box,
    balance: Slider,
    balance_row: gtk::Box,
    port: Choice,
    port_row: gtk::Box,
    device_token: WatcherToken,
}

#[derive(Debug)]
pub(super) enum DeviceGroupInput {
    DeviceSelected(usize),
    MuteClicked,
    VolumeChanged(f64),
    BalanceChanged(f64),
    PortSelected(usize),
    /// A change didn't work, so show what's really set again.
    Failed,
}

#[derive(Debug)]
pub(super) enum DeviceGroupCommandOutput {
    DevicesChanged,
    DeviceChanged,
}

#[relm4::component(pub(super))]
impl Component for DeviceGroupModel {
    type CommandOutput = DeviceGroupCommandOutput;
    type Input = DeviceGroupInput;
    type Output = ();
    type Init = AudioDirection;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "settings-group",
            set_orientation: gtk::Orientation::Vertical,
        }
    }

    fn init(
        direction: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        watch!(sender, [direction.changes()], |out| {
            let _ = out.send(DeviceGroupCommandOutput::DevicesChanged);
        });

        let input = sender.input_sender();
        let device = Choice::new({
            let input = input.clone();
            move |i| input.emit(DeviceGroupInput::DeviceSelected(i))
        });
        root.append(&control_row(&t!("sound-settings-device"), &device.widget));

        let volume = VolumeControl::new(
            direction,
            {
                let input = input.clone();
                move || input.emit(DeviceGroupInput::MuteClicked)
            },
            {
                let input = input.clone();
                move |level| input.emit(DeviceGroupInput::VolumeChanged(level))
            },
        );
        let volume_row = control_row(&t!("sound-settings-volume"), &volume.widget);
        root.append(&volume_row);

        let balance = Slider::new(-1.0, 1.0, {
            let input = input.clone();
            move |balance| input.emit(DeviceGroupInput::BalanceChanged(balance))
        });
        // The marks make the middle easy to hit. On both sides, to keep the
        // slider itself centered in the row.
        for position in [gtk::PositionType::Top, gtk::PositionType::Bottom] {
            balance.widget.add_mark(0.0, position, None);
        }
        balance.widget.set_has_origin(false);
        let sides = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        sides.append(&dim_label(&t!("sound-settings-left")));
        sides.append(&balance.widget);
        sides.append(&dim_label(&t!("sound-settings-right")));
        let balance_row = control_row(&t!("sound-settings-balance"), &sides);
        root.append(&balance_row);

        let port = Choice::new({
            let input = input.clone();
            move |i| input.emit(DeviceGroupInput::PortSelected(i))
        });
        let port_row = control_row(&t!("sound-settings-port"), &port.widget);
        root.append(&port_row);

        let mut model = DeviceGroupModel {
            direction,
            devices: Vec::new(),
            current: None,
            ports: Vec::new(),
            device,
            volume,
            volume_row,
            balance,
            balance_row,
            port,
            port_row,
            device_token: WatcherToken::new(),
        };
        model.show_devices();
        model.show_device();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        let input = sender.input_sender().clone();
        let failed = move || input.emit(DeviceGroupInput::Failed);

        if let DeviceGroupInput::DeviceSelected(i) = message {
            if let Some(device) = self.devices.get(i).cloned() {
                apply(async move { device.set_as_default().await }, failed);
            }
            return;
        }
        let Some(device) = self.current.clone() else {
            return;
        };
        match message {
            DeviceGroupInput::DeviceSelected(_) => {}
            DeviceGroupInput::MuteClicked => {
                apply(
                    async move { device.set_mute(!device.muted()).await },
                    failed,
                );
            }
            DeviceGroupInput::VolumeChanged(level) => {
                apply(async move { device.set_level(level).await }, failed);
            }
            DeviceGroupInput::BalanceChanged(balance) => {
                apply(async move { device.set_balance(balance).await }, failed);
            }
            DeviceGroupInput::PortSelected(i) => {
                if let Some(port) = self.ports.get(i).cloned() {
                    apply(async move { device.set_port(port).await }, failed);
                }
            }
            DeviceGroupInput::Failed => {
                self.show_devices();
                self.show_device();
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
            DeviceGroupCommandOutput::DevicesChanged => {
                self.show_devices();
                let token = self.device_token.reset();
                if let Some(device) = &self.current {
                    watch_cancellable!(sender, token, [device.changes()], |out| {
                        let _ = out.send(DeviceGroupCommandOutput::DeviceChanged);
                    });
                }
                self.show_device();
            }
            DeviceGroupCommandOutput::DeviceChanged => self.show_device(),
        }
    }
}

impl DeviceGroupModel {
    fn show_devices(&mut self) {
        self.devices = self.direction.devices();
        self.current = self.direction.default_device();
        let current = self.current.as_ref().map(AudioDevice::key);
        self.device.set(
            self.devices.iter().map(AudioDevice::description).collect(),
            self.devices.iter().position(|d| Some(d.key()) == current),
        );
        self.device.widget.set_sensitive(!self.devices.is_empty());
    }

    fn show_device(&mut self) {
        self.volume_row.set_visible(self.current.is_some());
        let Some(device) = &self.current else {
            self.balance_row.set_visible(false);
            self.port_row.set_visible(false);
            return;
        };

        self.volume.set(device.level(), device.muted());

        // Microphones have no use for it.
        let balance = device
            .balance()
            .filter(|_| self.direction == AudioDirection::Output);
        self.balance_row.set_visible(balance.is_some());
        self.balance.set(balance.unwrap_or_default());

        let (ports, active) = device.ports();
        self.port_row.set_visible(ports.len() > 1);
        self.port.set(
            ports.iter().map(|port| port.description.clone()).collect(),
            ports
                .iter()
                .position(|port| Some(&port.name) == active.as_ref()),
        );
        self.ports = ports.into_iter().map(|port| port.name).collect();
    }
}
