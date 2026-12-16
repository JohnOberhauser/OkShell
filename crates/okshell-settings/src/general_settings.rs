use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_common::text_entry_dialog::{
    TextEntryDialogInit, TextEntryDialogModel, TextEntryDialogOutput,
};
use okshell_config::config_manager::config_manager;
use okshell_config::errors::{
    ProfileCreateError, ProfileDeleteError, ProfileDuplicateError, ProfileRenameError,
};
use okshell_config::schema::config::{ConfigStoreFields, GeneralStoreFields};
use okshell_config::schema::location_query::{LocationQueryConfig, LocationQueryType, OrdF64};
use okshell_config::schema::temperature::TemperatureUnitConfig;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, ButtonExt, CastNone, OrientableExt, PopoverExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, Controller, gtk};

pub(crate) struct GeneralSettingsModel {
    active_profile: Option<String>,
    available_profiles: Vec<String>,
    pending_delete: Option<String>,
    profile_error: Option<String>,
    new_profile_dialog: Option<Controller<TextEntryDialogModel>>,
    rename_profile_dialog: Option<Controller<TextEntryDialogModel>>,
    duplicate_profile_dialog: Option<Controller<TextEntryDialogModel>>,
    time_format_24_h: bool,
    location_query_types: gtk::StringList,
    active_location_query_type: LocationQueryType,
    location_lat_lon: String,
    location_city: String,
    lat_lon_dialog: Option<Controller<TextEntryDialogModel>>,
    city_dialog: Option<Controller<TextEntryDialogModel>>,
    weather_unit_types: gtk::StringList,
    active_weather_unit_type: TemperatureUnitConfig,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum GeneralSettingsInput {
    TimeFormat24HToggled(bool),
    TimeFormat24HEffect(bool),
    ActiveProfileEffect(Option<String>),
    AvailableProfilesEffect(Vec<String>),
    NewProfileClicked,
    ActivateProfileClicked(String),
    NewProfileNameChosen(String),
    DialogCanceled,
    DeleteProfileClicked(String),
    DeleteProfileConfirmed(String),
    DeleteProfileCanceled,
    RenameProfileClicked(String),
    RenameProfileChosen(String, String),
    DuplicateProfileClicked(String),
    DuplicateProfileChosen(String, String),
    LocationQueryTypeSelected(LocationQueryType),
    LocationQueryEffect(LocationQueryConfig),
    ChangeCoordinatesClicked,
    ChangeCityClicked,
    LatLonChosen(String, String),
    CityChosen(String, String),
    WeatherUnitTypeSelected(TemperatureUnitConfig),
    WeatherUnitTypeEffect(TemperatureUnitConfig),
}

#[derive(Debug)]
pub(crate) enum GeneralSettingsOutput {}

pub(crate) struct GeneralSettingsInit {}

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
                        set_label: "General",
                        set_halign: gtk::Align::Start,
                    },

                    // ── Profiles ────────────────────────────────────────
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Horizontal,
                            set_spacing: 16,

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: true,
                                set_valign: gtk::Align::Center,

                                gtk::Label {
                                    set_css_classes: &["label-large-bold", "settings-section-title"],
                                    set_label: "Profiles",
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: "Each profile keeps its own configuration.",
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Button {
                                set_css_classes: &["label-medium", "ok-button-primary"],
                                set_label: "New",
                                set_valign: gtk::Align::Center,
                                connect_clicked[sender] => move |_| {
                                    sender.input(GeneralSettingsInput::NewProfileClicked);
                                },
                            },
                        },

                        #[name = "profile_list"]
                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,
                        },

                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            #[watch]
                            set_visible: model.profile_error.is_some(),
                            #[watch]
                            set_label: model.profile_error.as_deref().unwrap_or(""),
                        },
                    },

                    // ── Clock ───────────────────────────────────────────
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: "Clock",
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
                                        set_label: "24-hour time",
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: "Show 13:00 instead of 1:00 PM.",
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
                            set_label: "Weather",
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
                                        set_label: "Location source",
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: "How to determine the location.",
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
                                        set_label: "Coordinates",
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
                                    set_label: "Change",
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
                                        set_label: "City",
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
                                    set_label: "Change",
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
                                        set_label: "Units",
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: "Units for temperatures and other weather values.",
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
            let active_profile = config_manager().active_profile().get();
            sender_clone.input(GeneralSettingsInput::ActiveProfileEffect(active_profile));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let available_profiles = config_manager().available_profiles().get();
            sender_clone.input(GeneralSettingsInput::AvailableProfilesEffect(
                available_profiles,
            ));
        });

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

        let location_query_types = gtk::StringList::new(
            &LocationQueryType::all()
                .iter()
                .map(|p| p.label())
                .collect::<Vec<_>>(),
        );

        let weather_unit_types = gtk::StringList::new(
            &TemperatureUnitConfig::all()
                .iter()
                .map(|p| p.label())
                .collect::<Vec<_>>(),
        );

        let model = GeneralSettingsModel {
            active_profile: None,
            available_profiles: Vec::new(),
            pending_delete: None,
            profile_error: None,
            new_profile_dialog: None,
            rename_profile_dialog: None,
            duplicate_profile_dialog: None,
            time_format_24_h: false,
            location_query_types,
            active_location_query_type: config_manager()
                .config()
                .general()
                .weather_location_query()
                .get_untracked()
                .kind(),
            location_lat_lon: "0.0, 0.0".to_string(),
            location_city: "Nowhere".to_string(),
            lat_lon_dialog: None,
            city_dialog: None,
            weather_unit_types,
            active_weather_unit_type: config_manager()
                .config()
                .general()
                .temperature_unit()
                .get_untracked(),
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
            GeneralSettingsInput::ActivateProfileClicked(name) => {
                if self.active_profile.as_deref() != Some(name.as_str()) {
                    config_manager().set_active_profile(Some(name));
                }
            }
            GeneralSettingsInput::ActiveProfileEffect(profile) => {
                self.active_profile = profile;
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
            }
            GeneralSettingsInput::AvailableProfilesEffect(profiles) => {
                if self
                    .pending_delete
                    .as_ref()
                    .is_some_and(|p| !profiles.contains(p))
                {
                    self.pending_delete = None;
                }
                self.available_profiles = profiles;
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
            }
            GeneralSettingsInput::NewProfileClicked => {
                let dialog = TextEntryDialogModel::builder()
                    .launch(TextEntryDialogInit {
                        message: "Enter new profile name".to_string(),
                        negative_label: "Cancel".to_string(),
                        positive_label: "Create".to_string(),
                        entry_placeholder: "Profile name".to_string(),
                        entry2_placeholder: String::new(),
                        show_second_entry: false,
                    })
                    .forward(sender.input_sender(), |msg| match msg {
                        TextEntryDialogOutput::PositiveSelected(name, _) => {
                            GeneralSettingsInput::NewProfileNameChosen(name)
                        }
                        TextEntryDialogOutput::NegativeSelected => {
                            GeneralSettingsInput::DialogCanceled
                        }
                    });

                self.new_profile_dialog = Some(dialog);
            }
            GeneralSettingsInput::NewProfileNameChosen(name) => {
                self.profile_error = config_manager()
                    .create_profile(name.trim())
                    .err()
                    .map(|e| create_error_message(&e));
            }
            GeneralSettingsInput::RenameProfileClicked(name) => {
                self.profile_error = None;
                let from = name.clone();
                let dialog = TextEntryDialogModel::builder()
                    .launch(TextEntryDialogInit {
                        message: format!("Rename “{name}”"),
                        negative_label: "Cancel".to_string(),
                        positive_label: "Rename".to_string(),
                        entry_placeholder: "New name".to_string(),
                        entry2_placeholder: String::new(),
                        show_second_entry: false,
                    })
                    .forward(sender.input_sender(), move |msg| match msg {
                        TextEntryDialogOutput::PositiveSelected(to, _) => {
                            GeneralSettingsInput::RenameProfileChosen(from.clone(), to)
                        }
                        TextEntryDialogOutput::NegativeSelected => {
                            GeneralSettingsInput::DialogCanceled
                        }
                    });

                self.rename_profile_dialog = Some(dialog);
            }
            GeneralSettingsInput::RenameProfileChosen(from, to) => {
                self.profile_error = config_manager()
                    .rename_profile(&from, to.trim())
                    .err()
                    .map(|e| rename_error_message(&e));
            }
            GeneralSettingsInput::DuplicateProfileClicked(name) => {
                self.profile_error = None;
                let source = name.clone();
                let dialog = TextEntryDialogModel::builder()
                    .launch(TextEntryDialogInit {
                        message: format!("Duplicate “{name}” as"),
                        negative_label: "Cancel".to_string(),
                        positive_label: "Duplicate".to_string(),
                        entry_placeholder: format!("{name} copy"),
                        entry2_placeholder: String::new(),
                        show_second_entry: false,
                    })
                    .forward(sender.input_sender(), move |msg| match msg {
                        TextEntryDialogOutput::PositiveSelected(new, _) => {
                            GeneralSettingsInput::DuplicateProfileChosen(source.clone(), new)
                        }
                        TextEntryDialogOutput::NegativeSelected => {
                            GeneralSettingsInput::DialogCanceled
                        }
                    });

                self.duplicate_profile_dialog = Some(dialog);
            }
            GeneralSettingsInput::DuplicateProfileChosen(source, new) => {
                self.profile_error = config_manager()
                    .duplicate_profile(&source, new.trim())
                    .err()
                    .map(|e| duplicate_error_message(&e));
            }
            GeneralSettingsInput::DialogCanceled => {
                // do nothing
            }
            GeneralSettingsInput::DeleteProfileClicked(name) => {
                self.profile_error = None;
                self.pending_delete = Some(name);
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
            }
            GeneralSettingsInput::DeleteProfileConfirmed(name) => {
                self.pending_delete = None;
                if self.available_profiles.len() > 1 {
                    self.profile_error = config_manager()
                        .delete_profile(name.as_str())
                        .err()
                        .map(|e| delete_error_message(&e));
                }
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
            }
            GeneralSettingsInput::DeleteProfileCanceled => {
                self.pending_delete = None;
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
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
                        (true, true) => "Not set".to_string(),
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
                        message: "Enter location coordinates".to_string(),
                        negative_label: "Cancel".to_string(),
                        positive_label: "Done".to_string(),
                        entry_placeholder: "lat".to_string(),
                        entry2_placeholder: "lon".to_string(),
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
                        message: "Enter location details".to_string(),
                        negative_label: "Cancel".to_string(),
                        positive_label: "Done".to_string(),
                        entry_placeholder: "City".to_string(),
                        entry2_placeholder: "Country Code".to_string(),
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
        }

        self.update_view(widgets, sender);
    }
}

impl GeneralSettingsModel {
    fn rebuild_profile_rows(&self, list: &gtk::Box, sender: &ComponentSender<Self>) {
        while let Some(child) = list.first_child() {
            list.remove(&child);
        }

        let can_delete = self.available_profiles.len() > 1;

        for name in &self.available_profiles {
            let is_active = self.active_profile.as_deref() == Some(name.as_str());
            let is_pending = self.pending_delete.as_deref() == Some(name.as_str());

            let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
            row.add_css_class("settings-row");

            let text = gtk::Box::new(gtk::Orientation::Vertical, 0);
            text.set_hexpand(true);
            text.set_valign(gtk::Align::Center);

            let title = gtk::Label::new(Some(name));
            title.set_css_classes(&["label-medium", "settings-row-title"]);
            title.set_halign(gtk::Align::Start);
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            text.append(&title);

            let subtitle_text = if is_pending {
                Some("Delete this profile and its configuration?")
            } else {
                None
            };
            if let Some(subtitle_text) = subtitle_text {
                let subtitle = gtk::Label::new(Some(subtitle_text));
                subtitle.set_css_classes(&["label-small", "settings-row-subtitle"]);
                subtitle.set_halign(gtk::Align::Start);
                subtitle.set_xalign(0.0);
                subtitle.set_wrap(true);
                subtitle.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
                text.append(&subtitle);
            }

            row.append(&text);

            let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            buttons.set_valign(gtk::Align::Center);

            if is_pending {
                let cancel = gtk::Button::with_label("Cancel");
                cancel.set_css_classes(&["label-medium", "ok-button-surface-container-low"]);
                let s = sender.clone();
                cancel.connect_clicked(move |_| {
                    s.input(GeneralSettingsInput::DeleteProfileCanceled);
                });
                buttons.append(&cancel);

                let confirm = gtk::Button::with_label("Delete");
                confirm.set_css_classes(&["label-medium", "ok-button-primary"]);
                let s = sender.clone();
                let n = name.clone();
                confirm.connect_clicked(move |_| {
                    s.input(GeneralSettingsInput::DeleteProfileConfirmed(n.clone()));
                });
                buttons.append(&confirm);
            } else {
                if is_active {
                    let active = gtk::Label::new(Some("Active"));
                    active.set_css_classes(&["label-medium-bold", "settings-row-subtitle"]);
                    active.set_valign(gtk::Align::Center);
                    buttons.append(&active);
                } else {
                    let activate = gtk::Button::with_label("Activate");
                    activate.set_css_classes(&["label-medium", "ok-button-primary"]);
                    let s = sender.clone();
                    let n = name.clone();
                    activate.connect_clicked(move |_| {
                        s.input(GeneralSettingsInput::ActivateProfileClicked(n.clone()));
                    });
                    buttons.append(&activate);
                }

                let menu_items = gtk::Box::new(gtk::Orientation::Vertical, 2);
                let popover = gtk::Popover::new();
                popover.set_has_arrow(false);
                popover.set_position(gtk::PositionType::Bottom);
                popover.set_child(Some(&menu_items));

                let entries: [(&str, bool, fn(String) -> GeneralSettingsInput); 3] = [
                    ("Rename", true, GeneralSettingsInput::RenameProfileClicked),
                    (
                        "Duplicate",
                        true,
                        GeneralSettingsInput::DuplicateProfileClicked,
                    ),
                    (
                        "Delete",
                        can_delete,
                        GeneralSettingsInput::DeleteProfileClicked,
                    ),
                ];
                for (label, sensitive, make_input) in entries {
                    let item = gtk::Button::with_label(label);
                    item.set_css_classes(&["label-medium", "flat"]);
                    item.set_sensitive(sensitive);
                    if let Some(child) = item.child().and_downcast::<gtk::Label>() {
                        child.set_xalign(0.0);
                    }
                    let s = sender.clone();
                    let n = name.clone();
                    let p = popover.clone();
                    item.connect_clicked(move |_| {
                        p.popdown();
                        s.input(make_input(n.clone()));
                    });
                    menu_items.append(&item);
                }

                let more = gtk::MenuButton::new();
                more.set_icon_name("dots-vertical-symbolic");
                more.set_tooltip_text(Some("More actions"));
                more.set_valign(gtk::Align::Center);
                more.set_size_request(40, 40);
                more.set_popover(Some(&popover));
                if let Some(inner) = more.first_child() {
                    inner.add_css_class("ok-button-surface-container-low");
                }
                buttons.append(&more);
            }

            row.append(&buttons);
            list.append(&row);
        }
    }
}

const INVALID_NAME_MESSAGE: &str =
    "Profile names can't be empty, start with a dot, or contain slashes.";

fn create_error_message(e: &ProfileCreateError) -> String {
    match e {
        ProfileCreateError::InvalidName => INVALID_NAME_MESSAGE.to_string(),
        ProfileCreateError::AlreadyExists => "A profile with that name already exists.".to_string(),
        ProfileCreateError::Io(e) => format!("Couldn't create the profile: {e}"),
    }
}

fn rename_error_message(e: &ProfileRenameError) -> String {
    match e {
        ProfileRenameError::InvalidName => INVALID_NAME_MESSAGE.to_string(),
        ProfileRenameError::NotFound => "That profile no longer exists.".to_string(),
        ProfileRenameError::AlreadyExists => "A profile with that name already exists.".to_string(),
        ProfileRenameError::Io(e) => format!("Couldn't rename the profile: {e}"),
    }
}

fn duplicate_error_message(e: &ProfileDuplicateError) -> String {
    match e {
        ProfileDuplicateError::InvalidName => INVALID_NAME_MESSAGE.to_string(),
        ProfileDuplicateError::NotFound => "That profile no longer exists.".to_string(),
        ProfileDuplicateError::AlreadyExists => {
            "A profile with that name already exists.".to_string()
        }
        ProfileDuplicateError::Io(e) => format!("Couldn't duplicate the profile: {e}"),
    }
}

fn delete_error_message(e: &ProfileDeleteError) -> String {
    match e {
        ProfileDeleteError::NotFound => "That profile no longer exists.".to_string(),
        ProfileDeleteError::Io(e) => format!("Couldn't delete the profile: {e}"),
    }
}
