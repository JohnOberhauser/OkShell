//! Power page: the power profile, and the battery's charge limit and health.
//!
//! Like the network page, this changes the system rather than OkShell's config.

use crate::rows::{clear, control_row, detail_row};
use crate::settings_clamp::SettingsClamp;
use crate::sound_settings::controls::Choice;
use okshell_common::watch;
use okshell_i18n::t;
use okshell_services::{
    BatteryHealth, battery_health, battery_service, charge_limit_service, power_profile_service,
};
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tracing::warn;
use wayle_battery::types::DeviceType;
use wayle_power_profiles::types::profile::{PerformanceDegradationReason, PowerProfile};

pub(crate) struct PowerSettingsModel {
    profile_choice: Choice,
    /// The profiles in the dropdown, in order.
    profiles: Vec<PowerProfile>,
    profile_failed: bool,
    degraded: Option<String>,
    limit_supported: bool,
    limit_enabled: bool,
    /// A change was requested and hasn't finished.
    limit_pending: bool,
    limit_failed: bool,
    limit_description: String,
    health: Vec<BatteryHealth>,
}

#[derive(Debug)]
pub(crate) enum PowerSettingsInput {
    /// Health isn't watched, so it's read when the page shows.
    ReadHealth,
    ProfileSelected(usize),
    ChargeLimitToggled(bool),
}

#[derive(Debug)]
pub(crate) enum PowerSettingsCommandOutput {
    ProfilesChanged,
    /// Whether the requested change was made.
    ProfileSet(bool),
    ChargeLimitChanged,
    /// Whether the requested change was made.
    ChargeLimitSet(bool),
    HealthRead(Vec<BatteryHealth>),
}

#[relm4::component(pub)]
impl Component for PowerSettingsModel {
    type CommandOutput = PowerSettingsCommandOutput;
    type Input = PowerSettingsInput;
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
            connect_map => PowerSettingsInput::ReadHealth,

            SettingsClamp::new(720) {
                set_hexpand: true,

                #[wrap(Some)]
                set_child = &gtk::Box {
                    add_css_class: "settings-page",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 24,

                    gtk::Label {
                        set_css_classes: &["label-xl-bold", "settings-page-title"],
                        set_label: &t!("power-settings-title"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,
                        #[watch]
                        set_visible: !model.profiles.is_empty(),

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("power-settings-profile-section"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-error"],
                            set_label: &t!("power-settings-profile-failed"),
                            set_halign: gtk::Align::Start,
                            #[watch]
                            set_visible: model.profile_failed,
                        },
                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,

                            append: &control_row(
                                &t!("power-settings-profile"),
                                &model.profile_choice.widget,
                            ),
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_xalign: 0.0,
                            set_wrap: true,
                            #[watch]
                            set_visible: model.degraded.is_some(),
                            #[watch]
                            set_label: model.degraded.as_deref().unwrap_or_default(),
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,
                        #[watch]
                        set_visible: model.limit_supported || model.has_health(),

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("power-settings-battery-section"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-error"],
                            set_label: &t!("power-settings-limit-failed"),
                            set_halign: gtk::Align::Start,
                            #[watch]
                            set_visible: model.limit_failed,
                        },
                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,
                            set_visible: model.limit_supported,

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
                                        set_label: &t!("sysinfo-battery-charge-limit"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: model.limit_description.as_str(),
                                        set_halign: gtk::Align::Start,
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
                                        sender.input(PowerSettingsInput::ChargeLimitToggled(enabled));
                                        glib::Propagation::Proceed
                                    } @limit_handler,
                                },
                            },
                        },
                        #[name = "health_list"]
                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,
                            #[watch]
                            set_visible: model.has_health(),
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
        let power = &power_profile_service().power_profiles;
        watch!(
            sender,
            [
                power.profiles.watch(),
                power.active_profile.watch(),
                power.performance_degraded.watch()
            ],
            |out| {
                let _ = out.send(PowerSettingsCommandOutput::ProfilesChanged);
            }
        );

        let charge_limit = charge_limit_service();
        if let Some(charge_limit) = &charge_limit {
            watch!(sender, [charge_limit.watch()], |out| {
                let _ = out.send(PowerSettingsCommandOutput::ChargeLimitChanged);
            });
        }

        let choice_sender = sender.clone();
        let mut model = PowerSettingsModel {
            profile_choice: Choice::new(move |index| {
                choice_sender.input(PowerSettingsInput::ProfileSelected(index));
            }),
            profiles: Vec::new(),
            profile_failed: false,
            degraded: None,
            limit_supported: charge_limit.is_some(),
            limit_enabled: charge_limit.as_ref().is_some_and(|limit| limit.enabled()),
            limit_pending: false,
            limit_failed: false,
            limit_description: match charge_limit.and_then(|limit| limit.percent()) {
                Some(percent) => t!("sysinfo-battery-charge-limit-percent", percent = percent),
                None => t!("sysinfo-battery-charge-limit-description"),
            },
            health: Vec::new(),
        };
        model.read_profiles();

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
            PowerSettingsInput::ReadHealth => {
                sender.oneshot_command(async {
                    PowerSettingsCommandOutput::HealthRead(battery_health().await.unwrap_or_else(
                        |err| {
                            warn!(error = %err, "cannot read battery health");
                            Vec::new()
                        },
                    ))
                });
            }
            PowerSettingsInput::ProfileSelected(index) => {
                self.profile_failed = false;
                if let Some(profile) = self.profiles.get(index).copied() {
                    sender.oneshot_command(async move {
                        let result = power_profile_service()
                            .power_profiles
                            .set_active_profile(profile)
                            .await;
                        if let Err(err) = &result {
                            warn!(error = %err, "cannot change the power profile");
                        }
                        PowerSettingsCommandOutput::ProfileSet(result.is_ok())
                    });
                }
            }
            PowerSettingsInput::ChargeLimitToggled(enabled) => {
                self.limit_failed = false;
                if let Some(charge_limit) = charge_limit_service() {
                    self.limit_enabled = enabled;
                    self.limit_pending = true;
                    sender.oneshot_command(async move {
                        let result = charge_limit.set_enabled(enabled).await;
                        if let Err(err) = &result {
                            warn!(error = %err, "cannot change the battery charge limit");
                        }
                        PowerSettingsCommandOutput::ChargeLimitSet(result.is_ok())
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
            PowerSettingsCommandOutput::ProfilesChanged => self.read_profiles(),
            PowerSettingsCommandOutput::ProfileSet(changed) => {
                self.profile_failed = !changed;
                if !changed {
                    // Put the dropdown back.
                    self.read_profiles();
                }
            }
            PowerSettingsCommandOutput::ChargeLimitChanged => {
                if !self.limit_pending {
                    self.read_charge_limit();
                }
            }
            PowerSettingsCommandOutput::ChargeLimitSet(changed) => {
                self.limit_pending = false;
                self.limit_failed = !changed;
                // Put the switch back. After a change, the service may not have
                // heard from UPower yet, so leave the switch where it is.
                if !changed {
                    self.read_charge_limit();
                }
            }
            PowerSettingsCommandOutput::HealthRead(health) => {
                if health != self.health {
                    self.health = health;
                    clear(&widgets.health_list);
                    for (title, value) in health_rows(&self.health) {
                        widgets.health_list.append(&detail_row(&title, &value));
                    }
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl PowerSettingsModel {
    /// Whether this PC has anything to show on the page.
    pub(crate) fn has_content() -> bool {
        let battery = &battery_service().device;
        !power_profile_service()
            .power_profiles
            .profiles
            .get()
            .is_empty()
            || charge_limit_service().is_some()
            || (battery.is_present.get() && battery.device_type.get() == DeviceType::Battery)
    }

    fn has_health(&self) -> bool {
        !health_rows(&self.health).is_empty()
    }

    fn read_profiles(&mut self) {
        let power = &power_profile_service().power_profiles;
        self.profiles = power
            .profiles
            .get()
            .iter()
            .map(|profile| profile.profile)
            .filter(|profile| *profile != PowerProfile::Unknown)
            .collect();
        let active = power.active_profile.get();
        self.profile_choice.set(
            self.profiles.iter().map(profile_name).collect(),
            self.profiles.iter().position(|profile| *profile == active),
        );
        self.degraded = match power.performance_degraded.get() {
            PerformanceDegradationReason::None => None,
            PerformanceDegradationReason::LapDetected => Some(t!("power-settings-degraded-lap")),
            PerformanceDegradationReason::HighOperatingTemperature => {
                Some(t!("power-settings-degraded-heat"))
            }
            PerformanceDegradationReason::Unknown => Some(t!("power-settings-degraded")),
        };
    }

    fn read_charge_limit(&mut self) {
        self.limit_enabled = charge_limit_service().is_some_and(|limit| limit.enabled());
    }
}

fn profile_name(profile: &PowerProfile) -> String {
    match profile {
        PowerProfile::PowerSaver => t!("power-profile-power-saver"),
        PowerProfile::Balanced => t!("power-profile-balanced"),
        PowerProfile::Performance => t!("power-profile-performance"),
        PowerProfile::Unknown => t!("power-profile-unknown"),
    }
}

/// Titles and values for what's known. Batteries are only named if there are
/// several.
fn health_rows(batteries: &[BatteryHealth]) -> Vec<(String, String)> {
    let title = |title: String, battery: &BatteryHealth| {
        if batteries.len() > 1 {
            t!(
                "power-settings-row-for-battery",
                title = title,
                battery = battery.name.as_str()
            )
        } else {
            title
        }
    };

    let mut rows = Vec::new();
    for battery in batteries {
        if let Some(percent) = battery.percent {
            rows.push((
                title(t!("power-settings-health"), battery),
                t!(
                    "power-settings-health-value",
                    percent = format!("{percent:.0}")
                ),
            ));
        }
        if let Some(cycles) = battery.cycles {
            rows.push((
                title(t!("power-settings-cycles"), battery),
                cycles.to_string(),
            ));
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn battery(name: &str, percent: Option<f64>, cycles: Option<u32>) -> BatteryHealth {
        BatteryHealth {
            name: name.to_string(),
            percent,
            cycles,
        }
    }

    #[test]
    fn health_rows_only_show_what_is_known() {
        assert!(health_rows(&[battery("BAT0", None, None)]).is_empty());

        let rows = health_rows(&[battery("BAT0", Some(87.4), Some(312))]);
        assert_eq!(rows.len(), 2);
        assert!(rows[0].1.contains("87"));
        assert!(!rows[0].0.contains("BAT0"));
        assert_eq!(rows[1].1, "312");
    }

    #[test]
    fn several_batteries_are_named() {
        let rows = health_rows(&[
            battery("BAT0", Some(90.0), None),
            battery("BAT1", Some(60.0), None),
        ]);
        assert!(rows[0].0.contains("BAT0"));
        assert!(rows[1].0.contains("BAT1"));
    }
}
