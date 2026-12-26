use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_common::text_entry_dialog::{
    TextEntryDialogInit, TextEntryDialogModel, TextEntryDialogOutput,
};
use okshell_config::config_manager::config_manager;
use okshell_config::errors::{
    ProfileCreateError, ProfileDeleteError, ProfileDuplicateError, ProfileRenameError,
};
use okshell_config::schema::common::OrdF64;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::general::{
    General, GeneralStoreFields, LocationQueryConfig, LocationQueryType, RemovableDisks,
    TemperatureUnitConfig,
};
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::{
    BoxExt, ButtonExt, CastNone, FileExt, OrientableExt, PopoverExt, WidgetExt,
};
use relm4::gtk::{gio, glib};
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
    save_dirs: SaveDirs,
    removable_disks: RemovableDisks,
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
    SaveDirsEffect(SaveDirs),
    ChangeSaveDirClicked(SaveDirKind),
    ResetSaveDirClicked(SaveDirKind),
    RemovableDiskToggled(RemovableDiskOption, bool),
    RemovableDisksEffect(RemovableDisks),
}

#[derive(Debug)]
pub(crate) enum GeneralSettingsOutput {}

pub(crate) struct GeneralSettingsInit {}

/// Which removable disk switch was flipped.
#[derive(Debug, Clone, Copy)]
pub(crate) enum RemovableDiskOption {
    Automount,
    NotifyAdded,
    NotifyMounted,
    NotifyUnmounted,
}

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
                                    set_label: &t!("general-profiles-section"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("general-profiles-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Button {
                                set_css_classes: &["label-medium", "ok-button-primary"],
                                set_label: &t!("general-new-profile"),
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

                    // ── Removable disks ─────────────────────────────────
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("general-removable-disks-section"),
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
                                        set_label: &t!("general-automount"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("general-automount-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(automount_handler)]
                                    set_active: model.removable_disks.automount,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(GeneralSettingsInput::RemovableDiskToggled(RemovableDiskOption::Automount, enabled));
                                        glib::Propagation::Proceed
                                    } @automount_handler,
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
                                        set_label: &t!("general-notify-disk-added"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("general-notify-disk-added-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(notify_added_handler)]
                                    set_active: model.removable_disks.notify_on_added,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(GeneralSettingsInput::RemovableDiskToggled(RemovableDiskOption::NotifyAdded, enabled));
                                        glib::Propagation::Proceed
                                    } @notify_added_handler,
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
                                        set_label: &t!("general-notify-disk-mounted"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("general-notify-disk-mounted-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(notify_mounted_handler)]
                                    set_active: model.removable_disks.notify_on_mounted,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(GeneralSettingsInput::RemovableDiskToggled(RemovableDiskOption::NotifyMounted, enabled));
                                        glib::Propagation::Proceed
                                    } @notify_mounted_handler,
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
                                        set_label: &t!("general-notify-disk-unmounted"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("general-notify-disk-unmounted-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(notify_unmounted_handler)]
                                    set_active: model.removable_disks.notify_on_unmounted,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(GeneralSettingsInput::RemovableDiskToggled(RemovableDiskOption::NotifyUnmounted, enabled));
                                        glib::Propagation::Proceed
                                    } @notify_unmounted_handler,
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

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let general = config_manager().config().general().get();
            sender_clone.input(GeneralSettingsInput::SaveDirsEffect(
                SaveDirs::from_general(&general),
            ));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let removable_disks = config_manager().config().general().removable_disks().get();
            sender_clone.input(GeneralSettingsInput::RemovableDisksEffect(removable_disks));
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
            removable_disks: config_manager()
                .config()
                .general()
                .removable_disks()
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
                        message: t!("general-new-profile-dialog-message"),
                        negative_label: t!("common-cancel"),
                        positive_label: t!("general-new-profile-dialog-create"),
                        entry_placeholder: t!("general-new-profile-dialog-placeholder"),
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
                        message: t!(
                            "general-rename-profile-dialog-message",
                            name = name.as_str()
                        ),
                        negative_label: t!("common-cancel"),
                        positive_label: t!("common-rename"),
                        entry_placeholder: t!("general-rename-profile-dialog-placeholder"),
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
                        message: t!(
                            "general-duplicate-profile-dialog-message",
                            name = name.as_str()
                        ),
                        negative_label: t!("common-cancel"),
                        positive_label: t!("common-duplicate"),
                        entry_placeholder: t!(
                            "general-duplicate-profile-default-name",
                            name = name.as_str()
                        ),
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
            GeneralSettingsInput::RemovableDiskToggled(option, enabled) => {
                config_manager().update_config(|config| {
                    let disks = &mut config.general.removable_disks;
                    let field = match option {
                        RemovableDiskOption::Automount => &mut disks.automount,
                        RemovableDiskOption::NotifyAdded => &mut disks.notify_on_added,
                        RemovableDiskOption::NotifyMounted => &mut disks.notify_on_mounted,
                        RemovableDiskOption::NotifyUnmounted => &mut disks.notify_on_unmounted,
                    };
                    *field = enabled;
                });
            }
            GeneralSettingsInput::RemovableDisksEffect(removable_disks) => {
                self.removable_disks = removable_disks;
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

            if is_pending {
                let subtitle = gtk::Label::new(Some(&t!("general-delete-profile-confirm")));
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
                let cancel = gtk::Button::with_label(&t!("common-cancel"));
                cancel.set_css_classes(&["label-medium", "ok-button-surface-container-low"]);
                let s = sender.clone();
                cancel.connect_clicked(move |_| {
                    s.input(GeneralSettingsInput::DeleteProfileCanceled);
                });
                buttons.append(&cancel);

                let confirm = gtk::Button::with_label(&t!("common-delete"));
                confirm.set_css_classes(&["label-medium", "ok-button-primary"]);
                let s = sender.clone();
                let n = name.clone();
                confirm.connect_clicked(move |_| {
                    s.input(GeneralSettingsInput::DeleteProfileConfirmed(n.clone()));
                });
                buttons.append(&confirm);
            } else {
                if is_active {
                    let active = gtk::Label::new(Some(&t!("general-profile-active")));
                    active.set_css_classes(&["label-medium-bold", "settings-row-subtitle"]);
                    active.set_valign(gtk::Align::Center);
                    buttons.append(&active);
                } else {
                    let activate = gtk::Button::with_label(&t!("general-profile-activate"));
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

                let entries: [(String, bool, fn(String) -> GeneralSettingsInput); 3] = [
                    (
                        t!("common-rename"),
                        true,
                        GeneralSettingsInput::RenameProfileClicked,
                    ),
                    (
                        t!("common-duplicate"),
                        true,
                        GeneralSettingsInput::DuplicateProfileClicked,
                    ),
                    (
                        t!("common-delete"),
                        can_delete,
                        GeneralSettingsInput::DeleteProfileClicked,
                    ),
                ];
                for (label, sensitive, make_input) in entries {
                    let item = gtk::Button::with_label(&label);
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
                more.set_tooltip_text(Some(&t!("general-profile-more-actions")));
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

fn create_error_message(e: &ProfileCreateError) -> String {
    match e {
        ProfileCreateError::InvalidName => t!("general-profile-error-invalid-name"),
        ProfileCreateError::AlreadyExists => t!("general-profile-error-already-exists"),
        ProfileCreateError::Io(e) => t!("general-profile-error-create", error = e.to_string()),
    }
}

fn rename_error_message(e: &ProfileRenameError) -> String {
    match e {
        ProfileRenameError::InvalidName => t!("general-profile-error-invalid-name"),
        ProfileRenameError::NotFound => t!("general-profile-error-not-found"),
        ProfileRenameError::AlreadyExists => t!("general-profile-error-already-exists"),
        ProfileRenameError::Io(e) => t!("general-profile-error-rename", error = e.to_string()),
    }
}

fn duplicate_error_message(e: &ProfileDuplicateError) -> String {
    match e {
        ProfileDuplicateError::InvalidName => t!("general-profile-error-invalid-name"),
        ProfileDuplicateError::NotFound => t!("general-profile-error-not-found"),
        ProfileDuplicateError::AlreadyExists => t!("general-profile-error-already-exists"),
        ProfileDuplicateError::Io(e) => {
            t!("general-profile-error-duplicate", error = e.to_string())
        }
    }
}

fn delete_error_message(e: &ProfileDeleteError) -> String {
    match e {
        ProfileDeleteError::NotFound => t!("general-profile-error-not-found"),
        ProfileDeleteError::Io(e) => t!("general-profile-error-delete", error = e.to_string()),
    }
}
