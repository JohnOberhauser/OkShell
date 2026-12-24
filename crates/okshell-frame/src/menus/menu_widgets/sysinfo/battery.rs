use std::rc::Rc;

use okshell_common::watch;
use okshell_i18n::t;
use okshell_services::{BatteryHealth, battery_health, battery_service, charge_limit_service};
use okshell_utils::battery::{
    get_battery_icon, get_charging_battery_icon, spawn_battery_details_watcher,
};
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use tracing::warn;
use wayle_battery::types::DeviceState;

use super::level_anim::LevelAnim;

const LOW_PERCENT: f64 = 15.0;

#[derive(Debug, Clone)]
pub(crate) struct BatteryModel {
    charge_bar: Rc<LevelAnim>,
    present: bool,
    low: bool,
    icon_name: &'static str,
    charge_label: String,
    status_label: String,
    power_title: String,
    power_label: String,
    time_title: String,
    /// `None` when there is no estimate, e.g. while fully charged.
    time_label: Option<String>,
    /// `None` when it isn't known.
    health_label: Option<String>,
    limit_supported: bool,
    limit_enabled: bool,
    /// A change was requested and hasn't finished.
    limit_pending: bool,
    limit_description: String,
}

#[derive(Debug)]
pub(crate) enum BatteryInput {
    /// Health isn't watched, so it's read when the widget shows.
    ReadHealth,
    ChargeLimitToggled(bool),
}

#[derive(Debug)]
pub(crate) enum BatteryOutput {}

pub(crate) struct BatteryInit {}

#[derive(Debug)]
pub(crate) enum BatteryCommandOutput {
    BatteryStateChanged,
    ChargeLimitChanged,
    /// The requested change was made, or if false, refused.
    ChargeLimitSet(bool),
    HealthRead(Vec<BatteryHealth>),
}

#[relm4::component(pub)]
impl Component for BatteryModel {
    type CommandOutput = BatteryCommandOutput;
    type Input = BatteryInput;
    type Output = BatteryOutput;
    type Init = BatteryInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "battery-menu-widget",
            #[watch]
            set_class_active: ("low", model.low),
            #[watch]
            set_visible: model.present,
            connect_map => BatteryInput::ReadHealth,
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,
            set_hexpand: true,

            gtk::CenterBox {
                set_hexpand: true,

                #[wrap(Some)]
                set_start_widget = &gtk::Image {
                    add_css_class: "image-surface",
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    set_valign: gtk::Align::Center,
                    set_margin_end: 8,
                    #[watch]
                    set_icon_name: Some(model.icon_name),
                },

                #[wrap(Some)]
                set_center_widget = &gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: &t!("sysinfo-battery"),
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_hexpand: true,
                set_homogeneous: true,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-battery-charge"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: model.charge_label.as_str(),
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-battery-status"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: model.status_label.as_str(),
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_hexpand: true,
                set_homogeneous: true,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        #[watch]
                        set_label: model.power_title.as_str(),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: model.power_label.as_str(),
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,
                    #[watch]
                    set_visible: model.time_label.is_some(),

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        #[watch]
                        set_label: model.time_title.as_str(),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: model.time_label.as_deref().unwrap_or_default(),
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_hexpand: true,
                #[watch]
                set_visible: model.health_label.is_some(),

                gtk::Label {
                    add_css_class: "label-medium-bold",
                    set_label: &t!("sysinfo-battery-health"),
                    set_margin_end: 12,
                },

                gtk::Label {
                    add_css_class: "label-medium",
                    #[watch]
                    set_label: model.health_label.as_deref().unwrap_or_default(),
                },
            },

            #[local_ref]
            charge_bar -> gtk::LevelBar {},

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 12,
                set_visible: model.limit_supported,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-battery-charge-limit"),
                        set_xalign: 0.0,
                    },

                    gtk::Label {
                        add_css_class: "label-small",
                        set_label: model.limit_description.as_str(),
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_sensitive: !model.limit_pending,
                    #[watch]
                    #[block_signal(limit_handler)]
                    set_active: model.limit_enabled,
                    connect_state_set[sender] => move |_, enabled| {
                        sender.input(BatteryInput::ChargeLimitToggled(enabled));
                        glib::Propagation::Proceed
                    } @limit_handler,
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_battery_details_watcher(&sender, || BatteryCommandOutput::BatteryStateChanged);

        let charge_limit = charge_limit_service();
        if let Some(charge_limit) = &charge_limit {
            watch!(sender, [charge_limit.watch()], |out| {
                let _ = out.send(BatteryCommandOutput::ChargeLimitChanged);
            });
        }

        let mut model = BatteryModel {
            charge_bar: LevelAnim::new(),
            present: false,
            low: false,
            icon_name: get_battery_icon(0.0),
            charge_label: String::new(),
            status_label: String::new(),
            power_title: String::new(),
            power_label: String::new(),
            time_title: String::new(),
            time_label: None,
            health_label: None,
            limit_supported: charge_limit.is_some(),
            limit_enabled: charge_limit.as_ref().is_some_and(|limit| limit.enabled()),
            limit_pending: false,
            limit_description: match charge_limit.and_then(|limit| limit.percent()) {
                Some(percent) => t!("sysinfo-battery-charge-limit-percent", percent = percent),
                None => t!("sysinfo-battery-charge-limit-description"),
            },
        };

        // Fill labels and bar right away instead of waiting for the first update.
        model.refresh();

        let charge_bar = model.charge_bar.widget();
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
            BatteryInput::ReadHealth => {
                sender.oneshot_command(async {
                    BatteryCommandOutput::HealthRead(battery_health().await.unwrap_or_else(|err| {
                        warn!(error = %err, "cannot read battery health");
                        Vec::new()
                    }))
                });
            }
            BatteryInput::ChargeLimitToggled(enabled) => {
                if let Some(charge_limit) = charge_limit_service() {
                    self.limit_enabled = enabled;
                    self.limit_pending = true;
                    sender.oneshot_command(async move {
                        let result = charge_limit.set_enabled(enabled).await;
                        if let Err(err) = &result {
                            warn!(error = %err, "cannot change the battery charge limit");
                        }
                        BatteryCommandOutput::ChargeLimitSet(result.is_ok())
                    });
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
            BatteryCommandOutput::BatteryStateChanged => {
                self.refresh();
            }
            BatteryCommandOutput::HealthRead(health) => {
                self.health_label = format_health(&health);
            }
            BatteryCommandOutput::ChargeLimitChanged => {
                if !self.limit_pending {
                    self.read_charge_limit();
                }
            }
            BatteryCommandOutput::ChargeLimitSet(changed) => {
                self.limit_pending = false;
                // Put the switch back. After a change, the service may not have
                // heard from UPower yet, so leave the switch where it is.
                if !changed {
                    self.read_charge_limit();
                }
            }
        }
        self.update_view(widgets, sender);
    }
}

impl BatteryModel {
    fn read_charge_limit(&mut self) {
        self.limit_enabled = charge_limit_service().is_some_and(|limit| limit.enabled());
    }

    fn refresh(&mut self) {
        let battery = &battery_service().device;

        self.present = battery.is_present.get();
        if !self.present {
            return;
        }

        let percent = battery.percentage.get();
        let state = battery.state.get();

        self.low = percent <= LOW_PERCENT
            && matches!(state, DeviceState::Discharging | DeviceState::Empty);
        self.icon_name = match state {
            DeviceState::Charging | DeviceState::FullyCharged => get_charging_battery_icon(percent),
            _ => get_battery_icon(percent),
        };
        self.charge_label = format!("{:.0}%", percent);
        self.power_title = match state {
            DeviceState::Charging => t!("sysinfo-battery-charge-rate"),
            DeviceState::Discharging | DeviceState::Empty => t!("sysinfo-battery-power-draw"),
            // Neither charging nor discharging, so the rate has no direction.
            _ => t!("sysinfo-battery-power"),
        };
        self.power_label = format!("{:.1} W", battery.energy_rate.get().abs());
        self.status_label = match state {
            DeviceState::Charging => t!("sysinfo-battery-charging"),
            DeviceState::Discharging => t!("sysinfo-battery-discharging"),
            DeviceState::Empty => t!("sysinfo-battery-empty"),
            DeviceState::FullyCharged => t!("sysinfo-battery-full"),
            // Plugged in but held, e.g. by a charge limit.
            DeviceState::PendingCharge => t!("sysinfo-battery-not-charging"),
            DeviceState::PendingDischarge | DeviceState::Unknown => t!("sysinfo-battery-unknown"),
        };

        let seconds = if state == DeviceState::Charging {
            self.time_title = t!("sysinfo-battery-time-to-full");
            battery.time_to_full.get()
        } else {
            self.time_title = t!("sysinfo-battery-time-left");
            if state == DeviceState::Discharging {
                battery.time_to_empty.get()
            } else {
                0
            }
        };
        self.time_label = format_duration(seconds);

        self.charge_bar.animate_to(percent);
    }
}

/// Like "87%", or "87%, 60%" with two batteries.
fn format_health(batteries: &[BatteryHealth]) -> Option<String> {
    let percents: Vec<String> = batteries
        .iter()
        .filter_map(|battery| battery.percent)
        .map(|percent| format!("{percent:.0}%"))
        .collect();
    (!percents.is_empty()).then(|| percents.join(", "))
}

/// UPower reports 0 seconds while it has no estimate.
fn format_duration(seconds: i64) -> Option<String> {
    if seconds <= 0 {
        return None;
    }

    // Round up so the last minute shows as 1m rather than 0m.
    let total_minutes = (seconds + 59) / 60;
    let hours = total_minutes / 60;
    let minutes = total_minutes % 60;

    Some(if hours > 0 {
        t!(
            "sysinfo-battery-hours-minutes",
            hours = hours,
            minutes = minutes
        )
    } else {
        t!("sysinfo-battery-minutes", minutes = minutes)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_lists_the_batteries_that_report_it() {
        let battery = |percent| BatteryHealth {
            name: String::new(),
            percent,
            cycles: None,
        };
        assert_eq!(format_health(&[]), None);
        assert_eq!(format_health(&[battery(None)]), None);
        assert_eq!(
            format_health(&[battery(Some(87.4)), battery(None), battery(Some(60.0))]).as_deref(),
            Some("87%, 60%")
        );
    }
}
