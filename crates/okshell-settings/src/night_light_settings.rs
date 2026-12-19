use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::night_light::{
    NightLightStoreFields, TEMPERATURE_MAX, TEMPERATURE_MIN,
};
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::{BoxExt, CastNone, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct NightLightSettingsModel {
    default_temperature: u32,
    night_temperature: u32,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum NightLightSettingsInput {
    DefaultTemperatureChanged(u32),
    NightTemperatureChanged(u32),

    DefaultTemperatureEffect(u32),
    NightTemperatureEffect(u32),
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
                        set_label: "Night Light",
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: "Color temperature",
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
                                        set_label: "Default temperature",
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: "Kelvin, used while the night light is off. 6600 leaves colors unchanged.",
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
                                        set_label: "Night temperature",
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: "Kelvin, used while the night light is on. Lower values are warmer.",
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

        let model = NightLightSettingsModel {
            default_temperature: config_manager()
                .config()
                .night_light()
                .default_temperature()
                .get_untracked(),
            night_temperature: config_manager()
                .config()
                .night_light()
                .night_temperature()
                .get_untracked(),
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

            NightLightSettingsInput::DefaultTemperatureEffect(temp) => {
                self.default_temperature = temp;
            }
            NightLightSettingsInput::NightTemperatureEffect(temp) => {
                self.night_temperature = temp;
            }
        }

        self.update_view(widgets, sender);
    }
}
