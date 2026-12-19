use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::general::GeneralStoreFields;
use okshell_i18n::t;
use okshell_utils::weather::{
    get_temperature_string, get_weather_icon_name, get_wind_speed, get_wind_speed_units_string,
};
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::prelude::{BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};
use wayle_weather::{Astronomy, CurrentWeather, TemperatureUnit};

const PLACEHOLDER: &str = "--";
// Any icon from your icon set works here; it only needs to be the same size
// as the real condition icons so the layout doesn't shift.
const PLACEHOLDER_ICON: &str = "weather-clear-symbolic";

#[derive(Debug, Clone)]
pub(crate) struct CurrentModel {
    current_weather: Option<CurrentWeather>,
    astronomy: Option<Astronomy>,
    temperature_unit: TemperatureUnit,
    sunrise_time: String,
    sunset_time: String,
    format_24_h: bool,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum CurrentInput {
    Update(CurrentWeather, Astronomy),
    UpdateTemperatureUnit(TemperatureUnit),
    ChangeFormat(bool),
}

#[derive(Debug)]
pub(crate) enum CurrentOutput {}

pub(crate) struct CurrentInit {}

#[derive(Debug)]
pub(crate) enum CurrentCommandOutput {}

#[relm4::component(pub)]
impl Component for CurrentModel {
    type CommandOutput = CurrentCommandOutput;
    type Input = CurrentInput;
    type Output = CurrentOutput;
    type Init = CurrentInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "weather-container",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

            gtk::Label {
                add_css_class: "label-large-bold",
                set_label: &t!("weather-current-conditions"),
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_spacing: 8,
                    set_align: gtk::Align::Center,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,

                        gtk::Image {
                            add_css_class: "current-weather-icon",
                            #[watch]
                            set_icon_name: Some(model.icon_name()),
                            set_margin_end: 12,
                        },

                        gtk::Label {
                            add_css_class: "label-xl-bold",
                            #[watch]
                            set_label: model.temperature().as_str(),
                        },
                    },

                    gtk::Label {
                        add_css_class: "label-small",
                        set_align: gtk::Align::Start,
                        #[watch]
                        set_label: model.feels_like().as_str(),
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_spacing: 8,
                    set_align: gtk::Align::Center,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,

                        gtk::Image {
                            add_css_class: "current-weather-detail-icon",
                            set_icon_name: Some("weather-humidity-symbolic"),
                            set_margin_end: 8,
                        },

                        gtk::Label {
                            add_css_class: "label-small-bold",
                            #[watch]
                            set_label: model.humidity().as_str(),
                        },

                        gtk::Label {
                            add_css_class: "label-small",
                            set_label: &t!("weather-humidity-suffix"),
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,

                        gtk::Image {
                            add_css_class: "current-weather-detail-icon",
                            set_icon_name: Some("weather-uv-index-symbolic"),
                            set_margin_end: 8,
                        },

                        gtk::Label {
                            add_css_class: "label-small-bold",
                            #[watch]
                            set_label: model.uv_index().as_str(),
                        },

                        gtk::Label {
                            add_css_class: "label-small",
                            set_label: &t!("weather-uv-index-suffix"),
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,

                        gtk::Image {
                            add_css_class: "current-weather-detail-icon",
                            set_icon_name: Some("weather-windy-symbolic"),
                            set_margin_end: 8,
                        },

                        gtk::Label {
                            add_css_class: "label-small-bold",
                            #[watch]
                            set_label: model.wind_speed().as_str(),
                        },

                        gtk::Label {
                            add_css_class: "label-small",
                            #[watch]
                            set_label: get_wind_speed_units_string(
                                &model.temperature_unit,
                            ),
                        },
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-small",
                        set_label: &t!("weather-sunrise"),
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_halign: gtk::Align::Center,

                        gtk::Image {
                            add_css_class: "current-weather-detail-icon",
                            set_icon_name: Some("weather-sunrise-symbolic"),
                            set_margin_end: 8,
                        },

                        gtk::Label {
                            add_css_class: "label-small-bold",
                            #[watch]
                            set_label: model.sunrise_time.as_str(),
                        }
                    }
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-small",
                        set_label: &t!("weather-sunset"),
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_halign: gtk::Align::Center,

                        gtk::Image {
                            add_css_class: "current-weather-detail-icon",
                            set_icon_name: Some("weather-sunset-symbolic"),
                            set_margin_end: 8,
                        },

                        gtk::Label {
                            add_css_class: "label-small-bold",
                            #[watch]
                            set_label: model.sunset_time.as_str(),
                        }
                    }
                }
            }
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let base_config = config_manager().config();

        let mut effects = EffectScope::new();

        let config = base_config.clone();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config.clone();
            let temperature_unit = config.general().temperature_unit().get();
            sender_clone.input(CurrentInput::UpdateTemperatureUnit(TemperatureUnit::from(
                temperature_unit,
            )));
        });

        let sender_clone = sender.clone();
        let config = base_config.clone();
        effects.push(move |_| {
            let config = config.clone();
            let format_24_h = config.general().clock_format_24_h().get();
            sender_clone.input(CurrentInput::ChangeFormat(format_24_h));
        });

        let format_24_h = base_config
            .clone()
            .general()
            .clock_format_24_h()
            .get_untracked();

        let mut model = CurrentModel {
            current_weather: None,
            astronomy: None,
            temperature_unit: TemperatureUnit::from(
                base_config.general().temperature_unit().get_untracked(),
            ),
            sunrise_time: String::new(),
            sunset_time: String::new(),
            format_24_h,
            _effects: effects,
        };
        model.refresh_times();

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
            CurrentInput::Update(current_weather, astronomy) => {
                self.current_weather = Some(current_weather);
                self.astronomy = Some(astronomy);
                self.refresh_times();
            }
            CurrentInput::UpdateTemperatureUnit(temperature_unit) => {
                self.temperature_unit = temperature_unit;
            }
            CurrentInput::ChangeFormat(format_24_h) => {
                self.format_24_h = format_24_h;
                self.refresh_times();
            }
        }

        self.update_view(widgets, sender);
    }
}

impl CurrentModel {
    fn refresh_times(&mut self) {
        let fmt = if self.format_24_h {
            "%H:%M"
        } else {
            "%I:%M %p"
        };
        match &self.astronomy {
            Some(astronomy) => {
                self.sunrise_time = astronomy.sunrise.format(fmt).to_string();
                self.sunset_time = astronomy.sunset.format(fmt).to_string();
            }
            None => {
                self.sunrise_time = PLACEHOLDER.to_string();
                self.sunset_time = PLACEHOLDER.to_string();
            }
        }
    }

    fn icon_name(&self) -> &str {
        self.current_weather
            .as_ref()
            .map(|w| get_weather_icon_name(&w.condition, w.is_day))
            .unwrap_or(PLACEHOLDER_ICON)
    }

    fn temperature(&self) -> String {
        self.current_weather
            .as_ref()
            .map(|w| get_temperature_string(&w.temperature, &self.temperature_unit))
            .unwrap_or_else(|| PLACEHOLDER.to_string())
    }

    fn feels_like(&self) -> String {
        let value = self
            .current_weather
            .as_ref()
            .map(|w| get_temperature_string(&w.feels_like, &self.temperature_unit))
            .unwrap_or_else(|| PLACEHOLDER.to_string());
        t!("weather-feels-like", temperature = value)
    }

    fn humidity(&self) -> String {
        self.current_weather
            .as_ref()
            .map(|w| w.humidity.get().to_string())
            .unwrap_or_else(|| PLACEHOLDER.to_string())
    }

    fn uv_index(&self) -> String {
        self.current_weather
            .as_ref()
            .map(|w| w.uv_index.get().to_string())
            .unwrap_or_else(|| PLACEHOLDER.to_string())
    }

    fn wind_speed(&self) -> String {
        self.current_weather
            .as_ref()
            .map(|w| get_wind_speed(&w.wind_speed, &self.temperature_unit))
            .unwrap_or_else(|| PLACEHOLDER.to_string())
    }
}
