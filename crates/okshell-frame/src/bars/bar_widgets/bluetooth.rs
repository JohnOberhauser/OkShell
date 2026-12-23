use crate::bars::click_actions::connect_click_actions;
use okshell_config::schema::bars::{BluetoothClickAction, ClickActions};
use okshell_utils::bluetooth::{
    set_bluetooth_icon, spawn_bluetooth_enabled_watcher, toggle_bluetooth,
};
use okshell_utils::launch::run_shell_command;
use relm4::gtk::prelude::WidgetExt;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug, Clone)]
pub(crate) struct BluetoothModel {}

#[derive(Debug)]
pub(crate) enum BluetoothInput {}

#[derive(Debug)]
pub(crate) enum BluetoothOutput {
    Clicked,
}

pub(crate) struct BluetoothInit {
    pub clicks: ClickActions<BluetoothClickAction>,
}

#[derive(Debug)]
pub(crate) enum BluetoothCommandOutput {
    StatusChanged,
}

#[relm4::component(pub)]
impl Component for BluetoothModel {
    type CommandOutput = BluetoothCommandOutput;
    type Input = BluetoothInput;
    type Output = BluetoothOutput;
    type Init = BluetoothInit;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &["bluetooth-bar-widget", "ok-button-surface", "ok-bar-widget"],
            set_hexpand: false,
            set_vexpand: false,

            #[name="image"]
            gtk::Image {
                set_hexpand: true,
                set_vexpand: true,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_bluetooth_enabled_watcher(&sender, || BluetoothCommandOutput::StatusChanged);

        let model = BluetoothModel {};

        let widgets = view_output!();

        connect_click_actions(&root, params.clicks, move |click| match click.action {
            BluetoothClickAction::Nothing => {}
            BluetoothClickAction::OpenMenu => {
                sender.output(BluetoothOutput::Clicked).unwrap_or_default();
            }
            BluetoothClickAction::ToggleBluetooth => {
                tokio::spawn(toggle_bluetooth());
            }
            BluetoothClickAction::RunCommand => run_shell_command(&click.command),
        });

        ComponentParts { model, widgets }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            BluetoothCommandOutput::StatusChanged => {
                set_bluetooth_icon(&widgets.image);
            }
        }
    }
}
