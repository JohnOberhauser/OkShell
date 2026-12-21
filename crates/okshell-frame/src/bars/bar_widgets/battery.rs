use okshell_services::battery_service;
use okshell_utils::battery::{get_battery_icon, get_charging_battery_icon, spawn_battery_watcher};
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use wayle_battery::types::DeviceState;

#[derive(Debug, Clone)]
pub(crate) struct BatteryModel {}

#[derive(Debug)]
pub(crate) enum BatteryInput {}

#[derive(Debug)]
pub(crate) enum BatteryOutput {
    Clicked,
}

pub(crate) struct BatteryInit {}

#[derive(Debug)]
pub(crate) enum BatteryCommandOutput {
    BatteryStateChanged,
}

#[relm4::component(pub)]
impl Component for BatteryModel {
    type CommandOutput = BatteryCommandOutput;
    type Input = BatteryInput;
    type Output = BatteryOutput;
    type Init = BatteryInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Button {
            set_css_classes: &["battery-bar-widget", "ok-button-surface", "ok-bar-widget"],
            set_hexpand: false,
            set_vexpand: false,
            connect_clicked[sender] => move |_| {
                sender.output(BatteryOutput::Clicked).unwrap_or_default();
            },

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
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_battery_watcher(&sender, || BatteryCommandOutput::BatteryStateChanged);

        let model = BatteryModel {};

        let widgets = view_output!();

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
            BatteryCommandOutput::BatteryStateChanged => {
                let battery = battery_service().device.clone();

                let exists = battery.is_present.get();

                widgets.root.set_visible(exists);

                if !exists {
                    return;
                }

                let percent = battery.percentage.get();
                let state = battery.state.get();

                if state == DeviceState::Charging || state == DeviceState::FullyCharged {
                    widgets
                        .image
                        .set_icon_name(Some(get_charging_battery_icon(percent)));
                } else {
                    widgets.image.set_icon_name(Some(get_battery_icon(percent)));
                }
            }
        }
    }
}
