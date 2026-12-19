use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::common::TimeOfDay;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::night_light::{
    NightLightStoreFields, TEMPERATURE_MAX, TEMPERATURE_MIN,
};
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, CastNone, EditableExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct NightLightSettingsModel {
    default_temperature: u32,
    night_temperature: u32,
    schedule_enabled: bool,
    schedule_on_time: TimeOfDay,
    schedule_off_time: TimeOfDay,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum NightLightSettingsInput {
    DefaultTemperatureChanged(u32),
    NightTemperatureChanged(u32),
    ScheduleEnabledChanged(bool),
    ScheduleOnTimeChanged(TimeField, u8),
    ScheduleOffTimeChanged(TimeField, u8),

    DefaultTemperatureEffect(u32),
    NightTemperatureEffect(u32),
    ScheduleEnabledEffect(bool),
    ScheduleOnTimeEffect(TimeOfDay),
    ScheduleOffTimeEffect(TimeOfDay),
}

/// Which half of a time the hour / minute spin buttons changed.
#[derive(Debug, Clone, Copy)]
pub(crate) enum TimeField {
    Hour,
    Minute,
}

#[derive(Debug)]
pub(crate) enum NightLightSettingsOutput {}

pub(crate) struct NightLightSettingsInit {}

#[derive(Debug)]
pub(crate) enum NightLightSettingsCommandOutput {}

#[relm4::component(pub)]
impl Component for NightLightSettingsModel {
    type CommandOutput = NightLightSettingsCommandOutput;
    type Input = NightLightSettingsInput;
    type Output = NightLightSettingsOutput;
    type Init = NightLightSettingsInit;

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
                        set_label: &t!("night-light-page-title"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("night-light-color-temperature-section"),
                            set_halign: gtk::Align::Start,
                        },

                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,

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
                                        set_label: &t!("night-light-default-temperature"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("night-light-default-temperature-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (TEMPERATURE_MIN as f64, TEMPERATURE_MAX as f64),
                                    set_increments: (100.0, 500.0),
                                    #[watch]
                                    #[block_signal(default_temperature_handler)]
                                    set_value: model.default_temperature as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(NightLightSettingsInput::DefaultTemperatureChanged(s.value() as u32));
                                    } @default_temperature_handler,
                                },
                            },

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
                                        set_label: &t!("night-light-night-temperature"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("night-light-night-temperature-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (TEMPERATURE_MIN as f64, TEMPERATURE_MAX as f64),
                                    set_increments: (100.0, 500.0),
                                    #[watch]
                                    #[block_signal(night_temperature_handler)]
                                    set_value: model.night_temperature as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(NightLightSettingsInput::NightTemperatureChanged(s.value() as u32));
                                    } @night_temperature_handler,
                                },
                            },
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("night-light-schedule-section"),
                            set_halign: gtk::Align::Start,
                        },

                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,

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
                                        set_label: &t!("night-light-automatic-schedule"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("night-light-automatic-schedule-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(schedule_enabled_handler)]
                                    set_active: model.schedule_enabled,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(NightLightSettingsInput::ScheduleEnabledChanged(enabled));
                                        glib::Propagation::Proceed
                                    } @schedule_enabled_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: model.schedule_enabled,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("night-light-turn-on"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("night-light-turn-on-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Horizontal,
                                    set_spacing: 4,
                                    set_valign: gtk::Align::Center,

                                    gtk::SpinButton {
                                        set_orientation: gtk::Orientation::Vertical,
                                        set_range: (0.0, 23.0),
                                        set_increments: (1.0, 1.0),
                                        set_wrap: true,
                                        set_numeric: true,
                                        connect_output: two_digit_output,
                                        #[watch]
                                        #[block_signal(on_hour_handler)]
                                        set_value: model.schedule_on_time.hour() as f64,
                                        connect_value_changed[sender] => move |s| {
                                            sender.input(NightLightSettingsInput::ScheduleOnTimeChanged(TimeField::Hour, s.value() as u8));
                                        } @on_hour_handler,
                                    },

                                    gtk::Label {
                                        set_css_classes: &["label-large-bold"],
                                        set_label: ":",
                                    },

                                    gtk::SpinButton {
                                        set_orientation: gtk::Orientation::Vertical,
                                        set_range: (0.0, 59.0),
                                        set_increments: (1.0, 5.0),
                                        set_wrap: true,
                                        set_numeric: true,
                                        connect_output: two_digit_output,
                                        #[watch]
                                        #[block_signal(on_minute_handler)]
                                        set_value: model.schedule_on_time.minute() as f64,
                                        connect_value_changed[sender] => move |s| {
                                            sender.input(NightLightSettingsInput::ScheduleOnTimeChanged(TimeField::Minute, s.value() as u8));
                                        } @on_minute_handler,
                                    },
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: model.schedule_enabled,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("night-light-turn-off"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("night-light-turn-off-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Horizontal,
                                    set_spacing: 4,
                                    set_valign: gtk::Align::Center,

                                    gtk::SpinButton {
                                        set_orientation: gtk::Orientation::Vertical,
                                        set_range: (0.0, 23.0),
                                        set_increments: (1.0, 1.0),
                                        set_wrap: true,
                                        set_numeric: true,
                                        connect_output: two_digit_output,
                                        #[watch]
                                        #[block_signal(off_hour_handler)]
                                        set_value: model.schedule_off_time.hour() as f64,
                                        connect_value_changed[sender] => move |s| {
                                            sender.input(NightLightSettingsInput::ScheduleOffTimeChanged(TimeField::Hour, s.value() as u8));
                                        } @off_hour_handler,
                                    },

                                    gtk::Label {
                                        set_css_classes: &["label-large-bold"],
                                        set_label: ":",
                                    },

                                    gtk::SpinButton {
                                        set_orientation: gtk::Orientation::Vertical,
                                        set_range: (0.0, 59.0),
                                        set_increments: (1.0, 5.0),
                                        set_wrap: true,
                                        set_numeric: true,
                                        connect_output: two_digit_output,
                                        #[watch]
                                        #[block_signal(off_minute_handler)]
                                        set_value: model.schedule_off_time.minute() as f64,
                                        connect_value_changed[sender] => move |s| {
                                            sender.input(NightLightSettingsInput::ScheduleOffTimeChanged(TimeField::Minute, s.value() as u8));
                                        } @off_minute_handler,
                                    },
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
        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .night_light()
                .default_temperature()
                .get();
            sender_clone.input(NightLightSettingsInput::DefaultTemperatureEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .night_light()
                .night_temperature()
                .get();
            sender_clone.input(NightLightSettingsInput::NightTemperatureEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .night_light()
                .schedule_enabled()
                .get();
            sender_clone.input(NightLightSettingsInput::ScheduleEnabledEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .night_light()
                .schedule_on_time()
                .get();
            sender_clone.input(NightLightSettingsInput::ScheduleOnTimeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .night_light()
                .schedule_off_time()
                .get();
            sender_clone.input(NightLightSettingsInput::ScheduleOffTimeEffect(value));
        });

        let night_light = config_manager().config().night_light();
        let model = NightLightSettingsModel {
            default_temperature: night_light.clone().default_temperature().get_untracked(),
            night_temperature: night_light.clone().night_temperature().get_untracked(),
            schedule_enabled: night_light.clone().schedule_enabled().get_untracked(),
            schedule_on_time: night_light.clone().schedule_on_time().get_untracked(),
            schedule_off_time: night_light.schedule_off_time().get_untracked(),
            _effects: effects,
        };

        let widgets = view_output!();

        if let Some(viewport) = root.child().and_downcast::<gtk::Viewport>() {
            viewport.set_scroll_to_focus(false);
        }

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
            NightLightSettingsInput::DefaultTemperatureChanged(temp) => {
                config_manager().update_config(|config| {
                    config.night_light.default_temperature = temp;
                });
            }
            NightLightSettingsInput::NightTemperatureChanged(temp) => {
                config_manager().update_config(|config| {
                    config.night_light.night_temperature = temp;
                });
            }
            NightLightSettingsInput::ScheduleEnabledChanged(enabled) => {
                config_manager().update_config(|config| {
                    config.night_light.schedule_enabled = enabled;
                });
            }
            NightLightSettingsInput::ScheduleOnTimeChanged(field, value) => {
                let time = with_field(self.schedule_on_time, field, value);
                config_manager().update_config(|config| {
                    config.night_light.schedule_on_time = time;
                });
            }
            NightLightSettingsInput::ScheduleOffTimeChanged(field, value) => {
                let time = with_field(self.schedule_off_time, field, value);
                config_manager().update_config(|config| {
                    config.night_light.schedule_off_time = time;
                });
            }

            NightLightSettingsInput::DefaultTemperatureEffect(temp) => {
                self.default_temperature = temp;
            }
            NightLightSettingsInput::NightTemperatureEffect(temp) => {
                self.night_temperature = temp;
            }
            NightLightSettingsInput::ScheduleEnabledEffect(enabled) => {
                self.schedule_enabled = enabled;
            }
            NightLightSettingsInput::ScheduleOnTimeEffect(time) => {
                self.schedule_on_time = time;
            }
            NightLightSettingsInput::ScheduleOffTimeEffect(time) => {
                self.schedule_off_time = time;
            }
        }

        self.update_view(widgets, sender);
    }
}

/// `time` with its hour or minute replaced. Out-of-range values keep `time`.
fn with_field(time: TimeOfDay, field: TimeField, value: u8) -> TimeOfDay {
    let changed = match field {
        TimeField::Hour => TimeOfDay::new(value, time.minute()),
        TimeField::Minute => TimeOfDay::new(time.hour(), value),
    };
    changed.unwrap_or(time)
}

/// Shows a time spin button's value with a leading zero, like "07".
fn two_digit_output(spin: &gtk::SpinButton) -> glib::Propagation {
    spin.set_text(&format!("{:02}", spin.value() as u32));
    glib::Propagation::Stop
}
