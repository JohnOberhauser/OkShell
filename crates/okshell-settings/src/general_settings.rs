use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_common::text_entry_dialog::{
    TextEntryDialogInit, TextEntryDialogModel, TextEntryDialogOutput,
};
use okshell_config::config_manager::config_manager;
use okshell_config::schema::common::OrdF64;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::general::{
    General, GeneralStoreFields, LocationQueryConfig, LocationQueryType, TemperatureUnitConfig,
};
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::{BoxExt, ButtonExt, FileExt, OrientableExt, WidgetExt};
use relm4::gtk::{gio, glib};
use relm4::{Component, ComponentParts, ComponentSender, Controller, gtk};

pub(crate) struct GeneralSettingsModel {
    time_format_24_h: bool,
    location_query_types: gtk::StringList,
    active_location_query_type: LocationQueryType,
    location_lat_lon: String,
    location_city: String,
    lat_lon_dialog: Option<Controller<TextEntryDialogModel>>,
    city_dialog: Option<Controller<TextEntryDialogModel>>,
    weather_unit_types: gtk::StringList,
    active_weather_unit_type: TemperatureUnitConfig,
    save_dirs: SaveDirs,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum GeneralSettingsInput {
    TimeFormat24HToggled(bool),
    TimeFormat24HEffect(bool),
    DialogCanceled,
    LocationQueryTypeSelected(LocationQueryType),
    LocationQueryEffect(LocationQueryConfig),
    ChangeCoordinatesClicked,
    ChangeCityClicked,
    LatLonChosen(String, String),
    CityChosen(String, String),
    WeatherUnitTypeSelected(TemperatureUnitConfig),
    WeatherUnitTypeEffect(TemperatureUnitConfig),
    SaveDirsEffect(SaveDirs),
    ChangeSaveDirClicked(SaveDirKind),
    ResetSaveDirClicked(SaveDirKind),
}

#[derive(Debug)]
pub(crate) enum GeneralSettingsOutput {}

pub(crate) struct GeneralSettingsInit {}

/// Which save-folder setting a row edits.
#[derive(Debug, Clone, Copy)]
pub(crate) enum SaveDirKind {
    Screenshots,
    Recordings,
}

/// What the save-folder rows show.
#[derive(Debug, Clone, Default)]
pub(crate) struct SaveDirs {
    screenshot_label: String,
    screenshot_custom: bool,
    recording_label: String,
    recording_custom: bool,
}

impl SaveDirs {
    fn from_general(general: &General) -> Self {
        let is_set = |dir: &Option<String>| dir.as_deref().is_some_and(|d| !d.trim().is_empty());
        SaveDirs {
            screenshot_label: display_path(&general.screenshot_dir()),
            screenshot_custom: is_set(&general.screenshot_directory),
            recording_label: display_path(&general.screen_recording_dir()),
            recording_custom: is_set(&general.screen_recording_directory),
        }
    }
}

/// Show the home folder as `~`, e.g. `~/Pictures/Screenshots`.
pub(crate) fn display_path(path: &std::path::Path) -> String {
    match dirs::home_dir().and_then(|home| path.strip_prefix(home).ok().map(|p| p.to_path_buf())) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

#[derive(Debug)]
pub(crate) enum GeneralSettingsCommandOutput {}

#[relm4::component(pub)]
impl Component for GeneralSettingsModel {
    type CommandOutput = GeneralSettingsCommandOutput;
    type Input = GeneralSettingsInput;
    type Output = GeneralSettingsOutput;
    type Init = GeneralSettingsInit;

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
                        set_label: &t!("general-page-title"),
                        set_halign: gtk::Align::Start,
                    },

                    // ── Clock ───────────────────────────────────────────
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("general-clock-section"),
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
                                        set_label: &t!("general-24-hour-time"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("general-24-hour-time-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(time_format_handler)]
                                    set_active: model.time_format_24_h,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(GeneralSettingsInput::TimeFormat24HToggled(enabled));
                                        glib::Propagation::Proceed
                                    } @time_format_handler,
                                },
                            },
                        },
                    },

                    // ── Weather ─────────────────────────────────────────
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("general-weather-section"),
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
                                        set_label: &t!("general-location-source"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("general-location-source-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                #[name = "location_query_type_dropdown"]
                                gtk::DropDown {
                                    set_width_request: 200,
                                    set_valign: gtk::Align::Center,
                                    set_model: Some(&model.location_query_types),
                                    #[watch]
                                    #[block_signal(lqt_handler)]
                                    set_selected: LocationQueryType::all()
                                        .iter()
                                        .position(|k| k == &model.active_location_query_type)
                                        .unwrap_or(0) as u32,
                                    connect_selected_notify[sender] => move |dd| {
                                        let idx = dd.selected() as usize;
                                        if let Some(kind) = LocationQueryType::all().get(idx) {
                                            sender.input(GeneralSettingsInput::LocationQueryTypeSelected(*kind));
                                        }
                                    } @lqt_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                #[watch]
                                set_visible: model.active_location_query_type == LocationQueryType::Coordinates,
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("general-coordinates"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        #[watch]
                                        set_label: model.location_lat_lon.as_str(),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Button {
                                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                                    set_label: &t!("common-change"),
                                    set_valign: gtk::Align::Center,
                                    connect_clicked[sender] => move |_| {
                                        sender.input(GeneralSettingsInput::ChangeCoordinatesClicked);
                                    },
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                #[watch]
                                set_visible: model.active_location_query_type == LocationQueryType::City,
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("general-city"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        #[watch]
                                        set_label: model.location_city.as_str(),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Button {
                                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                                    set_label: &t!("common-change"),
                                    set_valign: gtk::Align::Center,
                                    connect_clicked[sender] => move |_| {
                                        sender.input(GeneralSettingsInput::ChangeCityClicked);
                                    },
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
                                        set_label: &t!("general-units"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("general-units-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                #[name = "weather_unit_type_dropdown"]
                                gtk::DropDown {
                                    set_width_request: 200,
                                    set_valign: gtk::Align::Center,
                                    set_model: Some(&model.weather_unit_types),
                                    #[watch]
                                    #[block_signal(unit_handler)]
                                    set_selected: TemperatureUnitConfig::all()
                                        .iter()
                                        .position(|k| k == &model.active_weather_unit_type)
                                        .unwrap_or(0) as u32,
                                    connect_selected_notify[sender] => move |dd| {
                                        let idx = dd.selected() as usize;
                                        if let Some(kind) = TemperatureUnitConfig::all().get(idx) {
                                            sender.input(GeneralSettingsInput::WeatherUnitTypeSelected(*kind));
                                        }
                                    } @unit_handler,
                                },
                            },
                        },
                    },

                    // ── Screenshots & recordings ────────────────────────
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("general-captures-section"),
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
                                        set_label: &t!("general-screenshot-folder"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        #[watch]
                                        set_label: &model.save_dirs.screenshot_label,
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_ellipsize: gtk::pango::EllipsizeMode::Middle,
                                    },
                                },

                                gtk::Button {
                                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                                    set_label: &t!("common-reset"),
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    set_visible: model.save_dirs.screenshot_custom,
                                    connect_clicked[sender] => move |_| {
                                        sender.input(GeneralSettingsInput::ResetSaveDirClicked(SaveDirKind::Screenshots));
                                    },
                                },

                                gtk::Button {
                                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                                    set_label: &t!("common-change"),
                                    set_valign: gtk::Align::Center,
                                    connect_clicked[sender] => move |_| {
                                        sender.input(GeneralSettingsInput::ChangeSaveDirClicked(SaveDirKind::Screenshots));
                                    },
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
                                        set_label: &t!("general-recording-folder"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        #[watch]
                                        set_label: &model.save_dirs.recording_label,
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_ellipsize: gtk::pango::EllipsizeMode::Middle,
                                    },
                                },

                                gtk::Button {
                                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                                    set_label: &t!("common-reset"),
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    set_visible: model.save_dirs.recording_custom,
                                    connect_clicked[sender] => move |_| {
                                        sender.input(GeneralSettingsInput::ResetSaveDirClicked(SaveDirKind::Recordings));
                                    },
                                },

                                gtk::Button {
                                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                                    set_label: &t!("common-change"),
                                    set_valign: gtk::Align::Center,
                                    connect_clicked[sender] => move |_| {
                                        sender.input(GeneralSettingsInput::ChangeSaveDirClicked(SaveDirKind::Recordings));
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
            let config = config_manager().config();
            let format = config.general().clock_format_24_h().get();
            sender_clone.input(GeneralSettingsInput::TimeFormat24HEffect(format));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let location_query = config.general().weather_location_query().get();
            sender_clone.input(GeneralSettingsInput::LocationQueryEffect(location_query));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.general().temperature_unit().get();
            sender_clone.input(GeneralSettingsInput::WeatherUnitTypeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let general = config_manager().config().general().get();
            sender_clone.input(GeneralSettingsInput::SaveDirsEffect(
                SaveDirs::from_general(&general),
            ));
        });

        let location_query_types = LocationQueryType::all()
            .iter()
            .map(|p| p.label())
            .collect::<gtk::StringList>();

        let weather_unit_types = TemperatureUnitConfig::all()
            .iter()
            .map(|p| p.label())
            .collect::<gtk::StringList>();

        let model = GeneralSettingsModel {
            time_format_24_h: false,
            location_query_types,
            active_location_query_type: config_manager()
                .config()
                .general()
                .weather_location_query()
                .get_untracked()
                .kind(),
            location_lat_lon: "0.0, 0.0".to_string(),
            location_city: t!("general-city-nowhere"),
            lat_lon_dialog: None,
            city_dialog: None,
            weather_unit_types,
            active_weather_unit_type: config_manager()
                .config()
                .general()
                .temperature_unit()
                .get_untracked(),
            save_dirs: SaveDirs::from_general(&config_manager().config().general().get_untracked()),
            _effects: effects,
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
            GeneralSettingsInput::DialogCanceled => {
                // do nothing
            }
            GeneralSettingsInput::TimeFormat24HToggled(format) => {
                let config_manager = config_manager();
                config_manager.update_config(|config| {
                    config.general.clock_format_24_h = format;
                });
            }
            GeneralSettingsInput::TimeFormat24HEffect(format) => {
                self.time_format_24_h = format;
            }
            GeneralSettingsInput::LocationQueryTypeSelected(query_type) => {
                let config_manager = config_manager();
                config_manager.update_config(|config| {
                    config.general.weather_location_query =
                        if query_type == LocationQueryType::Coordinates {
                            LocationQueryConfig::Coordinates {
                                lat: OrdF64(0.0),
                                lon: OrdF64(0.0),
                            }
                        } else {
                            LocationQueryConfig::City {
                                name: String::new(),
                                country: String::new(),
                            }
                        };
                });
            }
            GeneralSettingsInput::LocationQueryEffect(query) => match query {
                LocationQueryConfig::Coordinates { lat, lon } => {
                    self.location_lat_lon = format!("{}, {}", lat.0, lon.0);
                    self.active_location_query_type = LocationQueryType::Coordinates;
                }
                LocationQueryConfig::City { name, country } => {
                    self.location_city = match (name.is_empty(), country.is_empty()) {
                        (true, true) => t!("common-not-set"),
                        (false, true) => name,
                        (true, false) => country,
                        (false, false) => format!("{}, {}", name, country),
                    };
                    self.active_location_query_type = LocationQueryType::City;
                }
            },
            GeneralSettingsInput::ChangeCoordinatesClicked => {
                let dialog = TextEntryDialogModel::builder()
                    .launch(TextEntryDialogInit {
                        message: t!("general-coordinates-dialog-message"),
                        negative_label: t!("common-cancel"),
                        positive_label: t!("common-done"),
                        entry_placeholder: t!("general-coordinates-dialog-latitude"),
                        entry2_placeholder: t!("general-coordinates-dialog-longitude"),
                        show_second_entry: true,
                    })
                    .forward(sender.input_sender(), |msg| match msg {
                        TextEntryDialogOutput::PositiveSelected(lat, lon) => {
                            GeneralSettingsInput::LatLonChosen(lat, lon)
                        }
                        TextEntryDialogOutput::NegativeSelected => {
                            GeneralSettingsInput::DialogCanceled
                        }
                    });

                self.lat_lon_dialog = Some(dialog);
            }
            GeneralSettingsInput::ChangeCityClicked => {
                let dialog = TextEntryDialogModel::builder()
                    .launch(TextEntryDialogInit {
                        message: t!("general-city-dialog-message"),
                        negative_label: t!("common-cancel"),
                        positive_label: t!("common-done"),
                        entry_placeholder: t!("general-city-dialog-city"),
                        entry2_placeholder: t!("general-city-dialog-country-code"),
                        show_second_entry: true,
                    })
                    .forward(sender.input_sender(), |msg| match msg {
                        TextEntryDialogOutput::PositiveSelected(city, country) => {
                            GeneralSettingsInput::CityChosen(city, country)
                        }
                        TextEntryDialogOutput::NegativeSelected => {
                            GeneralSettingsInput::DialogCanceled
                        }
                    });

                self.city_dialog = Some(dialog);
            }
            GeneralSettingsInput::LatLonChosen(lat, lon) => {
                if let (Ok(lat), Ok(lon)) = (lat.parse::<f64>(), lon.parse::<f64>()) {
                    config_manager().update_config(|config| {
                        config.general.weather_location_query = LocationQueryConfig::Coordinates {
                            lat: OrdF64(lat),
                            lon: OrdF64(lon),
                        };
                    });
                }
            }
            GeneralSettingsInput::CityChosen(city, country) => {
                config_manager().update_config(|config| {
                    config.general.weather_location_query = LocationQueryConfig::City {
                        name: city,
                        country,
                    }
                })
            }
            GeneralSettingsInput::WeatherUnitTypeSelected(unit) => {
                config_manager().update_config(|config| {
                    config.general.temperature_unit = unit;
                })
            }
            GeneralSettingsInput::WeatherUnitTypeEffect(unit) => {
                self.active_weather_unit_type = unit;
            }
            GeneralSettingsInput::SaveDirsEffect(save_dirs) => {
                self.save_dirs = save_dirs;
            }
            GeneralSettingsInput::ChangeSaveDirClicked(kind) => {
                let title = match kind {
                    SaveDirKind::Screenshots => t!("general-choose-screenshot-folder"),
                    SaveDirKind::Recordings => t!("general-choose-recording-folder"),
                };
                let dialog = gtk::FileDialog::builder().title(title).modal(true).build();
                dialog.select_folder(gtk::Window::NONE, gio::Cancellable::NONE, move |result| {
                    if let Ok(file) = result
                        && let Some(path) = file.path()
                    {
                        let dir = Some(path.to_string_lossy().to_string());
                        config_manager().update_config(|config| match kind {
                            SaveDirKind::Screenshots => config.general.screenshot_directory = dir,
                            SaveDirKind::Recordings => {
                                config.general.screen_recording_directory = dir
                            }
                        });
                    }
                });
            }
            GeneralSettingsInput::ResetSaveDirClicked(kind) => {
                config_manager().update_config(|config| match kind {
                    SaveDirKind::Screenshots => config.general.screenshot_directory = None,
                    SaveDirKind::Recordings => config.general.screen_recording_directory = None,
                });
            }
        }

        self.update_view(widgets, sender);
    }
}
