use crate::settings_navigator::SettingsNavigator;
use crate::theme_settings::custom_theme_edit::editable_theme;
use crate::theme_settings::theme_colors::{ThemeColorsInit, ThemeColorsModel};
use crate::theme_settings::theme_editor::{ThemeEditorInit, ThemeEditorModel};
use okshell_common::scoped_effects::EffectScope;
use okshell_common::theme_card::{ThemeCardInput, ThemeCardModel, ThemeCardOutput};
use okshell_config::config_manager::config_manager;
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::common::{ContrastFilterStrength, ThemeFilterStrength};
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{
    CustomTheme, CustomThemeId, FontStoreFields, IconsStoreFields, MatugenContrast, MatugenMode,
    MatugenPreference, MatugenStoreFields, MatugenType, SizingStoreFields,
    ThemeAttributesStoreFields, ThemeStoreFields, Themes, WindowOpacity,
};
use okshell_i18n::t;
use okshell_matugen::matugen;
use okshell_matugen::static_theme_mapping::theme_definition;
use okshell_style::user_css::style_utils::list_available_styles;
use reactive_graph::graph::untrack;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::glib::types::StaticType;
use relm4::gtk::prelude::{BoxExt, ButtonExt, CastNone, ListModelExt, OrientableExt, WidgetExt};
use relm4::prelude::FactoryVecDeque;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::io;
use std::path::PathBuf;
use tracing::error;

/// Height of the theme card grid; it scrolls past this. Roughly 2–3 rows of cards.
const THEME_GRID_HEIGHT: i32 = 320;

#[derive(Debug)]
pub(crate) struct ThemeSettingsModel {
    navigator: SettingsNavigator,
    available_shell_icon_themes: gtk::StringList,
    active_shell_theme: String,
    available_app_icon_themes: gtk::StringList,
    active_apps_theme: String,
    apply_theme_filter: bool,
    avatar_theme_filter: bool,
    filter_strength: f64,
    contrast_strength: f64,
    monochrome_strength: f64,
    available_fonts: gtk::StringList,
    active_primary_font: String,
    active_secondary_font: String,
    active_tertiary_font: String,
    radius_widget: i32,
    radius_window: i32,
    border_width: i32,
    available_css: gtk::StringList,
    active_css: String,
    matugen_preferences: gtk::StringList,
    active_matugen_preference: MatugenPreference,
    matugen_types: gtk::StringList,
    active_matugen_type: MatugenType,
    matugen_modes: gtk::StringList,
    active_matugen_mode: MatugenMode,
    matugen_contrast: f64,
    matugen_contrast_debounce: Option<glib::JoinHandle<()>>,
    window_opacity: f64,
    theme_cards: Option<FactoryVecDeque<ThemeCardModel>>,
    /// The theme of each card, in order.
    themes: Vec<Themes>,
    create_failed: bool,
    /// Mistakes in theme files, one per line.
    theme_problems: String,
    current_theme: Themes,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ThemeSettingsInput {
    ShellIconThemeSelected(Option<String>),
    AppIconThemeSelected(Option<String>),
    ThemeFilterChanged(bool),
    AvatarFilterChanged(bool),
    FilterStrengthChanged(f64),
    ContrastStrengthChanged(f64),
    MonochromeStrengthChanged(f64),
    MatugenPreferenceSelected(MatugenPreference),
    MatugenTypeSelected(MatugenType),
    MatugenModeSelected(MatugenMode),
    MatugenContrastSelected(f64),
    WindowOpacitySelected(f64),
    ThemeSelected(Themes),
    /// Opens the page for reassigning the current theme's colors.
    OpenColors,
    /// Creates a custom theme from a small neutral one.
    New,
    /// Creates a custom theme that looks like the current one.
    Duplicate,
    ResetNavigation,
    CssFileSelected(Option<String>),
    PrimaryFontSelected(Option<String>),
    SecondaryFontSelected(Option<String>),
    TertiaryFontSelected(Option<String>),
    RadiusWidgetSelected(i32),
    RadiusWindowSelected(i32),
    BorderWidthSelected(i32),

    ShellIconEffect(String),
    AppIconEffect(String),
    ThemeFilterEffect(bool),
    AvatarFilterEffect(bool),
    FilterStrengthEffect(f64),
    ContrastStrengthEffect(f64),
    MonochromeStrengthEffect(f64),
    CssFileEffect(String),
    WindowOpacityEffect(f64),
    MatugenTypeEffect(MatugenType),
    MatugenPreferenceEffect(MatugenPreference),
    MatugenModeEffect(MatugenMode),
    MatugenContrastEffect(f64),
    ThemeEffect(Themes),
    OverridesEffect,
    CustomThemesEffect,
    ThemeProblemsEffect(String),
    PrimaryFontEffect(String),
    SecondaryFontEffect(String),
    TertiaryFontEffect(String),
    RadiusWidgetEffect(i32),
    RadiusWindowEffect(i32),
    BorderWidthEffect(i32),
}

#[derive(Debug)]
pub(crate) enum ThemeSettingsOutput {}

pub(crate) struct ThemeSettingsInit {}

#[derive(Debug)]
pub(crate) enum ThemeSettingsCommandOutput {}

#[relm4::component(pub)]
impl Component for ThemeSettingsModel {
    type CommandOutput = ThemeSettingsCommandOutput;
    type Input = ThemeSettingsInput;
    type Output = ThemeSettingsOutput;
    type Init = ThemeSettingsInit;

    view! {
        #[root]
        gtk::Box {
            set_hexpand: true,
            set_vexpand: true,

            // Built here, then moved into the navigator as its root page in init().
            #[name = "root_page"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 24,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("theme-color-scheme-section"),
                        set_halign: gtk::Align::Start,
                    },

                    // Fixed height so the rest of the page stays within reach;
                    // the grid scrolls inside it. The scroll guard sits on this
                    // wrapper rather than the scrolled window, so the grid
                    // handles a scroll first and only leftovers are swallowed.
                    #[name = "theme_scroll_guard"]
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,

                        gtk::ScrolledWindow {
                            add_css_class: "border-surface",
                            set_hexpand: true,
                            set_vexpand: false,
                            set_hscrollbar_policy: gtk::PolicyType::Never,
                            set_vscrollbar_policy: gtk::PolicyType::Automatic,
                            // Both bounds: the page sizes children to their minimum
                            // height, so a max alone collapses to a few pixels.
                            set_min_content_height: THEME_GRID_HEIGHT,
                            set_max_content_height: THEME_GRID_HEIGHT,

                            #[name = "flow_box"]
                            gtk::FlowBox {
                                add_css_class: "wallpaper-grid",
                                set_selection_mode: gtk::SelectionMode::None,
                                set_homogeneous: true,
                                set_min_children_per_line: 1,
                                set_max_children_per_line: 12,
                                set_column_spacing: 8,
                                set_row_spacing: 8,
                                set_valign: gtk::Align::Start,
                                set_hexpand: true,
                                set_activate_on_single_click: false,
                                set_margin_top: 8,
                                set_margin_bottom: 8,
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            #[watch]
                            set_sensitive: theme_definition(&model.current_theme).is_some(),
                            connect_clicked[sender] => move |_| {
                                sender.input(ThemeSettingsInput::OpenColors);
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        #[watch]
                                        set_label: &match &model.current_theme {
                                            Themes::Custom(_) => t!("theme-editor-title"),
                                            _ => t!("theme-customize-colors"),
                                        },
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        #[watch]
                                        set_label: &match &model.current_theme {
                                            Themes::Custom(_) => t!("theme-editor-description"),
                                            theme if theme_definition(theme).is_some() => {
                                                t!("theme-customize-colors-description")
                                            }
                                            _ => t!("theme-customize-colors-unavailable"),
                                        },
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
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
                                    set_label: &t!("theme-create"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    #[watch]
                                    set_label: &if model.create_failed {
                                        t!("theme-create-failed")
                                    } else {
                                        t!("theme-create-description")
                                    },
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Button {
                                set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                                set_label: &t!("theme-create-new"),
                                set_valign: gtk::Align::Center,
                                connect_clicked[sender] => move |_| {
                                    sender.input(ThemeSettingsInput::New);
                                },
                            },
                            gtk::Button {
                                set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                                set_label: &t!("common-duplicate"),
                                set_valign: gtk::Align::Center,
                                #[watch]
                                set_sensitive: theme_definition(&model.current_theme).is_some(),
                                connect_clicked[sender] => move |_| {
                                    sender.input(ThemeSettingsInput::Duplicate);
                                },
                            },
                        },
                    },

                    gtk::Label {
                        set_css_classes: &["label-small", "settings-error"],
                        #[watch]
                        set_visible: !model.theme_problems.is_empty(),
                        #[watch]
                        set_label: &model.theme_problems,
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("theme-wallpaper-colors-section"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Label {
                        set_css_classes: &["label-small", "settings-section-note"],
                        #[watch]
                        set_label: &if !matugen::is_installed() {
                            t!("theme-wallpaper-colors-needs-matugen")
                        } else if model.current_theme == Themes::Wallpaper {
                            t!("theme-wallpaper-colors-description")
                        } else {
                            t!("theme-wallpaper-colors-inactive-description")
                        },
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },

                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,
                        #[watch]
                        set_sensitive: model.current_theme == Themes::Wallpaper && matugen::is_installed(),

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
                                    set_label: &t!("theme-type"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-type-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&model.matugen_types),
                                #[watch]
                                #[block_signal(type_handler)]
                                set_selected: MatugenType::all()
                                    .iter()
                                    .position(|k| k == &model.active_matugen_type)
                                    .unwrap_or(0) as u32,
                                connect_selected_notify[sender] => move |dd| {
                                    if let Some(kind) = MatugenType::all().get(dd.selected() as usize) {
                                        sender.input(ThemeSettingsInput::MatugenTypeSelected(*kind));
                                    }
                                } @type_handler,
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
                                    set_label: &t!("theme-preference"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-preference-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&model.matugen_preferences),
                                #[watch]
                                #[block_signal(preference_handler)]
                                set_selected: MatugenPreference::all()
                                    .iter()
                                    .position(|k| k == &model.active_matugen_preference)
                                    .unwrap_or(0) as u32,
                                connect_selected_notify[sender] => move |dd| {
                                    if let Some(kind) = MatugenPreference::all().get(dd.selected() as usize) {
                                        sender.input(ThemeSettingsInput::MatugenPreferenceSelected(*kind));
                                    }
                                } @preference_handler,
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
                                    set_label: &t!("theme-mode"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-mode-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&model.matugen_modes),
                                #[watch]
                                #[block_signal(mode_handler)]
                                set_selected: MatugenMode::all()
                                    .iter()
                                    .position(|k| k == &model.active_matugen_mode)
                                    .unwrap_or(0) as u32,
                                connect_selected_notify[sender] => move |dd| {
                                    if let Some(kind) = MatugenMode::all().get(dd.selected() as usize) {
                                        sender.input(ThemeSettingsInput::MatugenModeSelected(*kind));
                                    }
                                } @mode_handler,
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
                                    set_label: &t!("theme-contrast"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-contrast-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::SpinButton {
                                set_valign: gtk::Align::Center,
                                set_range: (-1.0, 1.0),
                                set_increments: (0.1, 0.1),
                                set_digits: 2,
                                #[watch]
                                #[block_signal(matugen_contrast_handler)]
                                set_value: model.matugen_contrast,
                                connect_value_changed[sender] => move |s| {
                                    sender.input(ThemeSettingsInput::MatugenContrastSelected(s.value()));
                                } @matugen_contrast_handler,
                            },
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("theme-fonts-section"),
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
                                    set_label: &t!("theme-primary-font"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-primary-font-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&model.available_fonts),
                                set_enable_search: true,
                                set_expression: Some(&gtk::PropertyExpression::new(
                                    gtk::StringObject::static_type(),
                                    None::<gtk::Expression>,
                                    "string",
                                )),
                                #[watch]
                                #[block_signal(primary_font_handler)]
                                set_selected: (0..model.available_fonts.n_items())
                                    .find(|&i| model.available_fonts.string(i).as_deref() == Some(model.active_primary_font.as_str()))
                                    .unwrap_or(0),
                                connect_selected_notify[sender] => move |dd| {
                                    let selected = dd.selected_item()
                                        .and_downcast::<gtk::StringObject>()
                                        .map(|s| s.string().to_string());
                                    sender.input(ThemeSettingsInput::PrimaryFontSelected(selected));
                                } @primary_font_handler,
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
                                    set_label: &t!("theme-secondary-font"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-secondary-font-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&model.available_fonts),
                                set_enable_search: true,
                                set_expression: Some(&gtk::PropertyExpression::new(
                                    gtk::StringObject::static_type(),
                                    None::<gtk::Expression>,
                                    "string",
                                )),
                                #[watch]
                                #[block_signal(secondary_font_handler)]
                                set_selected: (0..model.available_fonts.n_items())
                                    .find(|&i| model.available_fonts.string(i).as_deref() == Some(model.active_secondary_font.as_str()))
                                    .unwrap_or(0),
                                connect_selected_notify[sender] => move |dd| {
                                    let selected = dd.selected_item()
                                        .and_downcast::<gtk::StringObject>()
                                        .map(|s| s.string().to_string());
                                    sender.input(ThemeSettingsInput::SecondaryFontSelected(selected));
                                } @secondary_font_handler,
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
                                    set_label: &t!("theme-tertiary-font"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-tertiary-font-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&model.available_fonts),
                                set_enable_search: true,
                                set_expression: Some(&gtk::PropertyExpression::new(
                                    gtk::StringObject::static_type(),
                                    None::<gtk::Expression>,
                                    "string",
                                )),
                                #[watch]
                                #[block_signal(tertiary_font_handler)]
                                set_selected: (0..model.available_fonts.n_items())
                                    .find(|&i| model.available_fonts.string(i).as_deref() == Some(model.active_tertiary_font.as_str()))
                                    .unwrap_or(0),
                                connect_selected_notify[sender] => move |dd| {
                                    let selected = dd.selected_item()
                                        .and_downcast::<gtk::StringObject>()
                                        .map(|s| s.string().to_string());
                                    sender.input(ThemeSettingsInput::TertiaryFontSelected(selected));
                                } @tertiary_font_handler,
                            },
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("theme-appearance-section"),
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
                                    set_label: &t!("theme-widget-corner-radius"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-widget-corner-radius-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::SpinButton {
                                set_valign: gtk::Align::Center,
                                set_range: (0.0, 1000.0),
                                set_increments: (1.0, 10.0),
                                #[watch]
                                #[block_signal(radius_widget_handler)]
                                set_value: model.radius_widget as f64,
                                connect_value_changed[sender] => move |s| {
                                    sender.input(ThemeSettingsInput::RadiusWidgetSelected(s.value() as i32));
                                } @radius_widget_handler,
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
                                    set_label: &t!("theme-window-corner-radius"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-window-corner-radius-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::SpinButton {
                                set_valign: gtk::Align::Center,
                                set_range: (0.0, 1000.0),
                                set_increments: (1.0, 10.0),
                                #[watch]
                                #[block_signal(radius_window_handler)]
                                set_value: model.radius_window as f64,
                                connect_value_changed[sender] => move |s| {
                                    sender.input(ThemeSettingsInput::RadiusWindowSelected(s.value() as i32));
                                } @radius_window_handler,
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
                                    set_label: &t!("theme-border-width"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-border-width-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::SpinButton {
                                set_valign: gtk::Align::Center,
                                set_range: (0.0, 20.0),
                                set_increments: (1.0, 10.0),
                                #[watch]
                                #[block_signal(border_width_handler)]
                                set_value: model.border_width as f64,
                                connect_value_changed[sender] => move |s| {
                                    sender.input(ThemeSettingsInput::BorderWidthSelected(s.value() as i32));
                                } @border_width_handler,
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
                                    set_label: &t!("theme-opacity"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-opacity-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::SpinButton {
                                set_valign: gtk::Align::Center,
                                set_range: (0.5, 1.0),
                                set_increments: (0.1, 0.1),
                                set_digits: 2,
                                #[watch]
                                #[block_signal(window_opacity_handler)]
                                set_value: model.window_opacity,
                                connect_value_changed[sender] => move |s| {
                                    sender.input(ThemeSettingsInput::WindowOpacitySelected(s.value()));
                                } @window_opacity_handler,
                            },
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("theme-icons-section"),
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
                                    set_label: &t!("theme-shell-icons"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-shell-icons-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&model.available_shell_icon_themes),
                                #[watch]
                                #[block_signal(shell_handler)]
                                set_selected: (0..model.available_shell_icon_themes.n_items())
                                    .find(|&i| model.available_shell_icon_themes.string(i).as_deref() == Some(model.active_shell_theme.as_str()))
                                    .unwrap_or(0),
                                connect_selected_notify[sender] => move |dd| {
                                    let selected = dd.selected_item()
                                        .and_downcast::<gtk::StringObject>()
                                        .map(|s| s.string().to_string());
                                    sender.input(ThemeSettingsInput::ShellIconThemeSelected(selected));
                                } @shell_handler,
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
                                    set_label: &t!("theme-app-icons"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-app-icons-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&model.available_app_icon_themes),
                                #[watch]
                                #[block_signal(app_handler)]
                                set_selected: (0..model.available_app_icon_themes.n_items())
                                    .find(|&i| model.available_app_icon_themes.string(i).as_deref() == Some(model.active_apps_theme.as_str()))
                                    .unwrap_or(0),
                                connect_selected_notify[sender] => move |dd| {
                                    let selected = dd.selected_item()
                                        .and_downcast::<gtk::StringObject>()
                                        .map(|s| s.string().to_string());
                                    sender.input(ThemeSettingsInput::AppIconThemeSelected(selected));
                                } @app_handler,
                            },
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("theme-app-icon-filter-section"),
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
                                    set_label: &t!("theme-icon-theme-filter"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-icon-theme-filter-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Switch {
                                set_valign: gtk::Align::Center,
                                #[watch]
                                #[block_signal(apply_theme_filter_handler)]
                                set_active: model.apply_theme_filter,
                                connect_state_set[sender] => move |_, enabled| {
                                    sender.input(ThemeSettingsInput::ThemeFilterChanged(enabled));
                                    glib::Propagation::Proceed
                                } @apply_theme_filter_handler,
                            },
                        },

                        gtk::Box {
                            add_css_class: "settings-row",
                            set_orientation: gtk::Orientation::Horizontal,
                            set_spacing: 16,
                            #[watch]
                            set_sensitive: model.apply_theme_filter,

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: true,
                                set_valign: gtk::Align::Center,

                                gtk::Label {
                                    set_css_classes: &["label-medium", "settings-row-title"],
                                    set_label: &t!("theme-filter-strength"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("common-filter-strength-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::SpinButton {
                                set_valign: gtk::Align::Center,
                                set_range: (0.0, 1.0),
                                set_increments: (0.1, 0.1),
                                set_digits: 2,
                                #[watch]
                                #[block_signal(filter_strength_handler)]
                                set_value: model.filter_strength,
                                connect_value_changed[sender] => move |s| {
                                    sender.input(ThemeSettingsInput::FilterStrengthChanged(s.value()));
                                } @filter_strength_handler,
                            },
                        },

                        gtk::Box {
                            add_css_class: "settings-row",
                            set_orientation: gtk::Orientation::Horizontal,
                            set_spacing: 16,
                            #[watch]
                            set_sensitive: model.apply_theme_filter,

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: true,
                                set_valign: gtk::Align::Center,

                                gtk::Label {
                                    set_css_classes: &["label-medium", "settings-row-title"],
                                    set_label: &t!("theme-monochrome-strength"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-monochrome-strength-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::SpinButton {
                                set_valign: gtk::Align::Center,
                                set_range: (0.0, 1.0),
                                set_increments: (0.1, 0.1),
                                set_digits: 2,
                                #[watch]
                                #[block_signal(monochrome_strength_handler)]
                                set_value: model.monochrome_strength,
                                connect_value_changed[sender] => move |s| {
                                    sender.input(ThemeSettingsInput::MonochromeStrengthChanged(s.value()));
                                } @monochrome_strength_handler,
                            },
                        },

                        gtk::Box {
                            add_css_class: "settings-row",
                            set_orientation: gtk::Orientation::Horizontal,
                            set_spacing: 16,
                            #[watch]
                            set_sensitive: model.apply_theme_filter,

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: true,
                                set_valign: gtk::Align::Center,

                                gtk::Label {
                                    set_css_classes: &["label-medium", "settings-row-title"],
                                    set_label: &t!("theme-contrast"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-icon-contrast-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::SpinButton {
                                set_valign: gtk::Align::Center,
                                set_range: (0.0, 2.0),
                                set_increments: (0.1, 0.1),
                                set_digits: 2,
                                #[watch]
                                #[block_signal(contrast_strength_handler)]
                                set_value: model.contrast_strength,
                                connect_value_changed[sender] => move |s| {
                                    sender.input(ThemeSettingsInput::ContrastStrengthChanged(s.value()));
                                } @contrast_strength_handler,
                            },
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("theme-user-picture-section"),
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
                                    set_label: &t!("theme-user-picture-filter"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-user-picture-filter-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Switch {
                                set_valign: gtk::Align::Center,
                                #[watch]
                                #[block_signal(avatar_theme_filter_handler)]
                                set_active: model.avatar_theme_filter,
                                connect_state_set[sender] => move |_, enabled| {
                                    sender.input(ThemeSettingsInput::AvatarFilterChanged(enabled));
                                    glib::Propagation::Proceed
                                } @avatar_theme_filter_handler,
                            },
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("theme-custom-css-section"),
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
                                    set_label: &t!("theme-style-sheet"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("theme-style-sheet-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&model.available_css),
                                #[watch]
                                #[block_signal(css_handler)]
                                set_selected: (0..model.available_css.n_items())
                                    .find(|&i| model.available_css.string(i).as_deref() == Some(model.active_css.as_str()))
                                    .unwrap_or(0),
                                connect_selected_notify[sender] => move |dd| {
                                    let selected = dd.selected_item()
                                        .and_downcast::<gtk::StringObject>()
                                        .map(|s| s.string().to_string());
                                    sender.input(ThemeSettingsInput::CssFileSelected(selected));
                                } @css_handler,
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
        let app_icon_themes = available_app_icon_themes();
        let theme_refs: Vec<&str> = app_icon_themes.iter().map(|s| s.as_str()).collect();
        let available_app_icon_themes = gtk::StringList::new(&theme_refs);

        let shell_icon_themes = available_shell_icon_themes();
        let shell_theme_refs: Vec<&str> = shell_icon_themes.iter().map(|s| s.as_str()).collect();
        let available_shell_icon_themes = gtk::StringList::new(&shell_theme_refs);

        let mut fonts = available_fonts();
        fonts.insert(0, none_label());
        let font_refs: Vec<&str> = fonts.iter().map(|s| s.as_str()).collect();
        let available_fonts = gtk::StringList::new(&font_refs);

        let mut style_sheets = list_available_styles();
        style_sheets.insert(0, none_label());
        let style_refs: Vec<&str> = style_sheets.iter().map(|s| s.as_str()).collect();
        let available_css = gtk::StringList::new(&style_refs);

        let matugen_preferences = MatugenPreference::all()
            .iter()
            .map(|p| p.label())
            .collect::<gtk::StringList>();

        let matugen_types = MatugenType::all()
            .iter()
            .map(|p| p.label())
            .collect::<gtk::StringList>();

        let matugen_modes = MatugenMode::all()
            .iter()
            .map(|p| p.label())
            .collect::<gtk::StringList>();

        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let theme = config.theme().icons().shell_icon_theme().get();
            sender_clone.input(ThemeSettingsInput::ShellIconEffect(theme));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let theme = config.theme().icons().app_icon_theme().get();
            sender_clone.input(ThemeSettingsInput::AppIconEffect(theme));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .icons()
                .apply_theme_filter()
                .get();
            sender_clone.input(ThemeSettingsInput::ThemeFilterEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .avatar_theme_filter()
                .get();
            sender_clone.input(ThemeSettingsInput::AvatarFilterEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .icons()
                .filter_strength()
                .get()
                .get();
            sender_clone.input(ThemeSettingsInput::FilterStrengthEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .icons()
                .monochrome_strength()
                .get()
                .get();
            sender_clone.input(ThemeSettingsInput::MonochromeStrengthEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .icons()
                .contrast_strength()
                .get()
                .get();
            sender_clone.input(ThemeSettingsInput::ContrastStrengthEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().css_file().get();
            sender_clone.input(ThemeSettingsInput::CssFileEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().window_opacity().get();
            sender_clone.input(ThemeSettingsInput::WindowOpacityEffect(value.get()));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().matugen().scheme_type().get();
            sender_clone.input(ThemeSettingsInput::MatugenTypeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().matugen().preference().get();
            sender_clone.input(ThemeSettingsInput::MatugenPreferenceEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().matugen().mode().get();
            sender_clone.input(ThemeSettingsInput::MatugenModeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().matugen().contrast().get();
            sender_clone.input(ThemeSettingsInput::MatugenContrastEffect(value.get()));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().theme().get();
            sender_clone.input(ThemeSettingsInput::ThemeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let _ = config_manager().config().theme().overrides().get();
            sender_clone.input(ThemeSettingsInput::OverridesEffect);
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let _ = custom_themes().get();
            sender_clone.input(ThemeSettingsInput::CustomThemesEffect);
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let problems = custom_themes()
                .problems()
                .iter()
                .flat_map(|(id, problems)| {
                    problems
                        .iter()
                        .map(move |problem| format!("{}.yaml: {problem}", id.as_str()))
                })
                .collect::<Vec<_>>()
                .join("\n");
            sender_clone.input(ThemeSettingsInput::ThemeProblemsEffect(problems));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().font().primary().get();
            sender_clone.input(ThemeSettingsInput::PrimaryFontEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().font().secondary().get();
            sender_clone.input(ThemeSettingsInput::SecondaryFontEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().font().tertiary().get();
            sender_clone.input(ThemeSettingsInput::TertiaryFontEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().sizing().radius_widget().get();
            sender_clone.input(ThemeSettingsInput::RadiusWidgetEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().sizing().radius_window().get();
            sender_clone.input(ThemeSettingsInput::RadiusWindowEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let value = config.theme().attributes().sizing().border_width().get();
            sender_clone.input(ThemeSettingsInput::BorderWidthEffect(value));
        });

        let mut model = ThemeSettingsModel {
            navigator: SettingsNavigator::new(),
            available_shell_icon_themes,
            active_shell_theme: config_manager()
                .config()
                .theme()
                .icons()
                .shell_icon_theme()
                .get_untracked(),
            available_app_icon_themes,
            active_apps_theme: config_manager()
                .config()
                .theme()
                .icons()
                .app_icon_theme()
                .get_untracked(),
            avatar_theme_filter: config_manager()
                .config()
                .theme()
                .avatar_theme_filter()
                .get_untracked(),
            apply_theme_filter: config_manager()
                .config()
                .theme()
                .icons()
                .apply_theme_filter()
                .get_untracked(),
            filter_strength: config_manager()
                .config()
                .theme()
                .icons()
                .filter_strength()
                .get_untracked()
                .get(),
            contrast_strength: config_manager()
                .config()
                .theme()
                .icons()
                .contrast_strength()
                .get_untracked()
                .get(),
            monochrome_strength: config_manager()
                .config()
                .theme()
                .icons()
                .monochrome_strength()
                .get_untracked()
                .get(),
            available_fonts,
            active_primary_font: config_manager()
                .config()
                .theme()
                .attributes()
                .font()
                .primary()
                .get_untracked(),
            active_secondary_font: config_manager()
                .config()
                .theme()
                .attributes()
                .font()
                .secondary()
                .get_untracked(),
            active_tertiary_font: config_manager()
                .config()
                .theme()
                .attributes()
                .font()
                .tertiary()
                .get_untracked(),
            radius_widget: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .radius_widget()
                .get_untracked(),
            radius_window: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .radius_window()
                .get_untracked(),
            border_width: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .border_width()
                .get_untracked(),
            available_css,
            active_css: {
                let css = config_manager().config().theme().css_file().get_untracked();
                if css.is_empty() { none_label() } else { css }
            },
            matugen_preferences,
            active_matugen_preference: config_manager()
                .config()
                .theme()
                .matugen()
                .preference()
                .get_untracked(),
            matugen_types,
            active_matugen_type: config_manager()
                .config()
                .theme()
                .matugen()
                .scheme_type()
                .get_untracked(),
            matugen_modes,
            active_matugen_mode: config_manager()
                .config()
                .theme()
                .matugen()
                .mode()
                .get_untracked(),
            matugen_contrast: config_manager()
                .config()
                .theme()
                .matugen()
                .contrast()
                .get_untracked()
                .get(),
            matugen_contrast_debounce: None,
            window_opacity: config_manager()
                .config()
                .theme()
                .attributes()
                .window_opacity()
                .get_untracked()
                .get(),
            theme_cards: None,
            themes: Vec::new(),
            create_failed: false,
            theme_problems: String::new(),
            current_theme: config_manager().config().theme().theme().get_untracked(),
            _effects: effects,
        };

        let widgets = view_output!();

        root.remove(&widgets.root_page);
        model
            .navigator
            .push_root(&t!("theme-page-title"), &widgets.root_page);
        root.append(&model.navigator.widget());

        // Keep scrolling inside the theme grid from leaking to the page. GTK
        // passes the scroll on to the page once the grid hits its top or bottom
        // (and during touchpad deceleration), which makes the page jump. This
        // sits on a wrapper so the grid's own scrolled window handles the event
        // first; a controller on the scrolled window itself would block it.
        let swallow_scroll = gtk::EventControllerScroll::new(
            gtk::EventControllerScrollFlags::BOTH_AXES | gtk::EventControllerScrollFlags::KINETIC,
        );
        swallow_scroll.connect_scroll(|_, _, _| glib::Propagation::Stop);
        widgets.theme_scroll_guard.add_controller(swallow_scroll);

        let theme_cards = FactoryVecDeque::builder()
            .launch(widgets.flow_box.clone())
            .forward(sender.input_sender(), |msg| match msg {
                ThemeCardOutput::Selected(theme) => ThemeSettingsInput::ThemeSelected(theme),
            });

        model.theme_cards = Some(theme_cards);
        model.rebuild_cards();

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
            ThemeSettingsInput::ShellIconThemeSelected(theme) => {
                if let Some(theme) = theme {
                    config_manager().update_config(|config| {
                        config.theme.icons.shell_icon_theme = theme;
                    });
                }
            }
            ThemeSettingsInput::AppIconThemeSelected(theme) => {
                if let Some(theme) = theme {
                    config_manager().update_config(|config| {
                        config.theme.icons.app_icon_theme = theme;
                    });
                }
            }
            ThemeSettingsInput::ThemeFilterChanged(apply) => {
                config_manager().update_config(|config| {
                    config.theme.icons.apply_theme_filter = apply;
                })
            }
            ThemeSettingsInput::AvatarFilterChanged(apply) => {
                config_manager().update_config(|config| {
                    config.theme.avatar_theme_filter = apply;
                })
            }
            ThemeSettingsInput::FilterStrengthChanged(value) => {
                config_manager().update_config(|config| {
                    config.theme.icons.filter_strength = ThemeFilterStrength::new(value);
                })
            }
            ThemeSettingsInput::MonochromeStrengthChanged(value) => {
                config_manager().update_config(|config| {
                    config.theme.icons.monochrome_strength = ThemeFilterStrength::new(value);
                })
            }
            ThemeSettingsInput::ContrastStrengthChanged(value) => {
                config_manager().update_config(|config| {
                    config.theme.icons.contrast_strength = ContrastFilterStrength::new(value);
                })
            }
            ThemeSettingsInput::MatugenPreferenceSelected(preference) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.preference = preference;
                });
            }
            ThemeSettingsInput::MatugenTypeSelected(scheme_type) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.scheme_type = scheme_type;
                });
            }
            ThemeSettingsInput::MatugenModeSelected(mode) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.mode = mode;
                });
            }
            ThemeSettingsInput::MatugenContrastSelected(contrast) => {
                if let Some(handle) = self.matugen_contrast_debounce.take() {
                    handle.abort();
                }
                self.matugen_contrast_debounce = Some(glib::spawn_future_local(async move {
                    glib::timeout_future(std::time::Duration::from_millis(500)).await;
                    config_manager().update_config(|config| {
                        config.theme.matugen.contrast = MatugenContrast::new(contrast);
                    });
                }));
            }
            ThemeSettingsInput::WindowOpacitySelected(opacity) => {
                config_manager().update_config(|config| {
                    config.theme.attributes.window_opacity = WindowOpacity::new(opacity);
                });
            }
            ThemeSettingsInput::ThemeSelected(theme) => {
                self.select_theme(theme);
            }
            ThemeSettingsInput::New => {
                let theme = CustomTheme::starter(t!("theme-new-name"));
                self.edit_new_theme(custom_themes().create(theme));
            }
            ThemeSettingsInput::Duplicate => {
                self.edit_new_theme(duplicate_theme(&self.current_theme));
            }
            ThemeSettingsInput::ThemeProblemsEffect(problems) => {
                self.theme_problems = problems;
            }
            ThemeSettingsInput::OpenColors => {
                if let Themes::Custom(id) = &self.current_theme {
                    self.open_editor(id);
                    return;
                }
                let page = ThemeColorsModel::builder()
                    .launch(ThemeColorsInit {
                        theme: self.current_theme.clone(),
                        navigator: self.navigator.clone(),
                    })
                    .detach();
                self.navigator.push_controller(
                    &t!("theme-customize-colors"),
                    Some(&self.current_theme.label()),
                    page,
                );
            }
            ThemeSettingsInput::ResetNavigation => {
                self.navigator.pop_to_root();
            }
            ThemeSettingsInput::OverridesEffect => {
                if let Some(theme_cards) = &self.theme_cards {
                    theme_cards.broadcast(ThemeCardInput::Refresh);
                }
            }
            ThemeSettingsInput::CustomThemesEffect => {
                // The editor follows changes to its theme, but not its removal.
                if matches!(self.current_theme, Themes::Custom(_))
                    && theme_definition(&self.current_theme).is_none()
                {
                    self.navigator.pop_to_root();
                }
                if self.themes != Themes::available() {
                    self.rebuild_cards();
                } else {
                    sender.input(ThemeSettingsInput::OverridesEffect);
                }
            }
            ThemeSettingsInput::CssFileSelected(css_file) => {
                config_manager().update_config(|config| {
                    match css_file.as_deref().filter(|v| *v != none_label()) {
                        None => config.theme.css_file = String::new(),
                        Some(file) => config.theme.css_file = file.to_string(),
                    }
                });
            }
            ThemeSettingsInput::PrimaryFontSelected(font) => {
                config_manager().update_config(|config| {
                    match font.as_deref().filter(|v| *v != none_label()) {
                        None => config.theme.attributes.font.primary = String::new(),
                        Some(font) => config.theme.attributes.font.primary = font.to_string(),
                    }
                });
            }
            ThemeSettingsInput::SecondaryFontSelected(font) => {
                config_manager().update_config(|config| {
                    match font.as_deref().filter(|v| *v != none_label()) {
                        None => config.theme.attributes.font.secondary = String::new(),
                        Some(font) => config.theme.attributes.font.secondary = font.to_string(),
                    }
                });
            }
            ThemeSettingsInput::TertiaryFontSelected(font) => {
                config_manager().update_config(|config| {
                    match font.as_deref().filter(|v| *v != none_label()) {
                        None => config.theme.attributes.font.tertiary = String::new(),
                        Some(font) => config.theme.attributes.font.tertiary = font.to_string(),
                    }
                });
            }
            ThemeSettingsInput::RadiusWidgetSelected(radius) => {
                config_manager().update_config(|config| {
                    config.theme.attributes.sizing.radius_widget = radius;
                })
            }
            ThemeSettingsInput::RadiusWindowSelected(radius) => {
                config_manager().update_config(|config| {
                    config.theme.attributes.sizing.radius_window = radius;
                })
            }
            ThemeSettingsInput::BorderWidthSelected(width) => {
                config_manager().update_config(|config| {
                    config.theme.attributes.sizing.border_width = width;
                })
            }

            ThemeSettingsInput::ShellIconEffect(theme) => {
                self.active_shell_theme = theme;
            }
            ThemeSettingsInput::AppIconEffect(theme) => {
                self.active_apps_theme = theme;
            }
            ThemeSettingsInput::ThemeFilterEffect(filter) => {
                self.apply_theme_filter = filter;
            }
            ThemeSettingsInput::AvatarFilterEffect(filter) => {
                self.avatar_theme_filter = filter;
            }
            ThemeSettingsInput::FilterStrengthEffect(value) => {
                self.filter_strength = value;
            }
            ThemeSettingsInput::ContrastStrengthEffect(value) => {
                self.contrast_strength = value;
            }
            ThemeSettingsInput::MonochromeStrengthEffect(value) => {
                self.monochrome_strength = value;
            }
            ThemeSettingsInput::CssFileEffect(file) => {
                self.active_css = file;
            }
            ThemeSettingsInput::WindowOpacityEffect(opacity) => {
                self.window_opacity = opacity;
            }
            ThemeSettingsInput::MatugenTypeEffect(matugen_type) => {
                self.active_matugen_type = matugen_type;
            }
            ThemeSettingsInput::MatugenPreferenceEffect(preference) => {
                self.active_matugen_preference = preference;
            }
            ThemeSettingsInput::MatugenModeEffect(matugen_mode) => {
                self.active_matugen_mode = matugen_mode;
            }
            ThemeSettingsInput::MatugenContrastEffect(matugen_contrast) => {
                self.matugen_contrast = matugen_contrast;
            }
            ThemeSettingsInput::ThemeEffect(theme) => {
                // The color pages edit one theme; leave them if another one was
                // selected elsewhere.
                if theme != self.current_theme {
                    self.navigator.pop_to_root();
                }
                self.show_selected(theme);
            }
            ThemeSettingsInput::PrimaryFontEffect(font) => {
                self.active_primary_font = font;
            }
            ThemeSettingsInput::SecondaryFontEffect(font) => {
                self.active_secondary_font = font;
            }
            ThemeSettingsInput::TertiaryFontEffect(font) => {
                self.active_tertiary_font = font;
            }
            ThemeSettingsInput::RadiusWidgetEffect(radius) => {
                self.radius_widget = radius;
            }
            ThemeSettingsInput::RadiusWindowEffect(radius) => {
                self.radius_window = radius;
            }
            ThemeSettingsInput::BorderWidthEffect(radius) => {
                self.border_width = radius;
            }
        }

        self.update_view(widgets, sender);
    }
}

impl ThemeSettingsModel {
    fn select_theme(&mut self, theme: Themes) {
        self.show_selected(theme.clone());
        config_manager().update_config(|config| {
            config.theme.theme = theme;
        });
    }

    fn show_selected(&mut self, theme: Themes) {
        if let Some(theme_cards) = &self.theme_cards {
            theme_cards.broadcast(ThemeCardInput::SelectionChanged(theme.clone()));
        }
        self.create_failed = false;
        self.current_theme = theme;
    }

    /// Creates a card for every theme, replacing the old ones.
    fn rebuild_cards(&mut self) {
        self.themes = Themes::available();
        if let Some(theme_cards) = &mut self.theme_cards {
            let mut guard = theme_cards.guard();
            guard.clear();
            for theme in &self.themes {
                guard.push_back(theme.clone());
            }
        }
    }

    /// Selects a theme that was just created and opens it in the editor.
    fn edit_new_theme(&mut self, created: io::Result<CustomThemeId>) {
        match created {
            Ok(id) => {
                self.select_theme(Themes::Custom(id.clone()));
                self.open_editor(&id);
            }
            Err(e) => {
                error!("failed to create a theme: {e}");
                self.create_failed = true;
            }
        }
    }

    fn open_editor(&self, id: &CustomThemeId) {
        let Some(theme) = untrack(|| editable_theme(id)) else {
            return;
        };
        let page = ThemeEditorModel::builder()
            .launch(ThemeEditorInit {
                id: id.clone(),
                theme,
                navigator: self.navigator.clone(),
            })
            .detach();
        self.navigator
            .push_controller(&t!("theme-editor-title"), None, page);
    }
}

/// Saves `theme`, with the user's color changes, as a new custom theme.
fn duplicate_theme(theme: &Themes) -> io::Result<CustomThemeId> {
    let overrides = config_manager()
        .config()
        .theme()
        .overrides()
        .get_untracked();
    let copy = theme_definition(theme)
        .ok_or_else(|| io::Error::other(format!("{theme:?} has no fixed colors")))?
        .with_overrides(overrides.for_theme(theme))
        .to_custom(t!("theme-duplicate-name", name = theme.label()));
    custom_themes().create(copy)
}

fn available_shell_icon_themes() -> Vec<String> {
    let mut themes = std::collections::HashSet::new();

    let search_paths = [dirs::home_dir().map(|h| h.join(".config/okshell/icons"))];

    for path in search_paths.iter().flatten() {
        let Ok(entries) = std::fs::read_dir(path) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.join("index.theme").exists()
                && let Some(name) = entry.file_name().to_str()
            {
                themes.insert(name.to_string());
            }
        }
    }

    themes.insert("OkMaterial".to_string());
    themes.insert("OkPhosphor".to_string());

    let mut themes: Vec<_> = themes.into_iter().collect();
    themes.sort();
    themes
}

fn available_app_icon_themes() -> Vec<String> {
    let mut themes = std::collections::HashSet::new();

    let search_paths = [
        dirs::home_dir().map(|h| h.join(".local/share/icons")),
        Some(PathBuf::from("/usr/share/icons")),
        Some(PathBuf::from("/usr/local/share/icons")),
    ];

    for path in search_paths.iter().flatten() {
        let Ok(entries) = std::fs::read_dir(path) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.join("index.theme").exists()
                && let Some(name) = entry.file_name().to_str()
            {
                themes.insert(name.to_string());
            }
        }
    }

    themes.remove("OkPhosphor");
    themes.remove("OkMaterial");

    let mut themes: Vec<_> = themes.into_iter().collect();
    themes.sort();
    themes
}

fn available_fonts() -> Vec<String> {
    let Some(fc) = fontconfig::Fontconfig::new() else {
        return vec![];
    };

    let Ok(pattern) = fontconfig::Pattern::new(&fc) else {
        return vec![];
    };
    let Ok(font_set) = fontconfig::list_fonts(&pattern, None) else {
        return vec![];
    };

    let mut families = std::collections::HashSet::new();
    for font_pattern in font_set.iter() {
        if let Ok(family) = font_pattern.get_string(fontconfig::FC_FAMILY) {
            families.insert(family.to_string());
        }
    }

    let mut families: Vec<_> = families.into_iter().collect();
    families.sort();
    families
}

/// First entry of the font and style sheet dropdowns; stands for an empty
/// config value.
fn none_label() -> String {
    t!("common-none")
}
