use crate::menus::list_height::{EXPANDED_MIN_HEIGHT, min_list_height};
use okshell_common::scoped_effects::EffectScope;
use okshell_common::theme_card::{ThemeCardInput, ThemeCardModel, ThemeCardOutput};
use okshell_config::config_manager::config_manager;
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::menus::ListHeight;
use okshell_config::schema::theme::{
    MatugenContrast, MatugenMode, MatugenPreference, MatugenStoreFields, MatugenType,
    ThemeStoreFields, Themes,
};
use okshell_i18n::t;
use okshell_matugen::matugen;
use okshell_matugen::static_theme_mapping::static_theme;
use okshell_utils::dropdown::close_on_click;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::factory::FactoryVecDeque;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

/// Max height of the theme card grid before it starts scrolling, unless it expands or its
/// min height is larger. Tune to roughly 2–3 rows of cards.
const THEME_GRID_MAX_HEIGHT: i32 = 320;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeFilter {
    All,
    Light,
    Dark,
}

impl ThemeFilter {
    pub fn label(&self) -> String {
        match self {
            ThemeFilter::All => t!("common-all"),
            ThemeFilter::Light => t!("theme-picker-light"),
            ThemeFilter::Dark => t!("theme-picker-dark"),
        }
    }

    fn matches(self, theme: &Themes) -> bool {
        let overrides = config_manager()
            .config()
            .theme()
            .overrides()
            .get_untracked();
        let is_dark = static_theme(theme, &overrides, None).map(|t| t.is_dark_mode);
        match (self, is_dark) {
            (ThemeFilter::All, _) => true,
            (ThemeFilter::Light, Some(false)) => true,
            (ThemeFilter::Dark, Some(true)) => true,
            _ => false,
        }
    }
}

#[derive(Debug)]
pub(crate) struct ThemePickerMenuWidgetModel {
    theme_cards: Option<FactoryVecDeque<ThemeCardModel>>,
    /// The theme of each card, in order.
    themes: Vec<Themes>,
    active_theme_filter: ThemeFilter,
    current_theme: Themes,

    matugen_preferences: gtk::StringList,
    active_matugen_preference: MatugenPreference,
    matugen_types: gtk::StringList,
    active_matugen_type: MatugenType,
    matugen_modes: gtk::StringList,
    active_matugen_mode: MatugenMode,
    matugen_contrast: f64,

    _effects: EffectScope,
}

impl ThemePickerMenuWidgetModel {
    fn show_selected(&mut self, theme: Themes) {
        if let Some(theme_cards) = &self.theme_cards {
            theme_cards.broadcast(ThemeCardInput::SelectionChanged(theme.clone()));
        }
        self.current_theme = theme;
    }

    /// Creates a card for every theme, replacing the old ones.
    fn rebuild_cards(&mut self, flow_box: &gtk::FlowBox) {
        self.themes = Themes::available();
        if let Some(theme_cards) = &mut self.theme_cards {
            let mut guard = theme_cards.guard();
            guard.clear();
            for theme in &self.themes {
                guard.push_back(theme.clone());
            }
        }
        self.apply_filter(flow_box);
    }

    /// Hides non-matching cards instead of rebuilding the factory.
    /// `set_filter_func` re-runs the filter immediately.
    fn apply_filter(&self, flow_box: &gtk::FlowBox) {
        let themes = self.themes.clone();
        let filter = self.active_theme_filter;
        flow_box.set_filter_func(move |child| {
            usize::try_from(child.index())
                .ok()
                .and_then(|i| themes.get(i))
                .is_none_or(|theme| filter.matches(theme))
        });
    }
}

#[derive(Debug)]
pub(crate) enum ThemePickerMenuWidgetInput {
    ThemeSelected(Themes),
    ThemeEffect(Themes),
    OverridesEffect,
    CustomThemesEffect,
    ThemeFilterSelected(ThemeFilter),

    MatugenPreferenceSelected(MatugenPreference),
    MatugenTypeSelected(MatugenType),
    MatugenModeSelected(MatugenMode),
    MatugenContrastSelected(f64),

    MatugenTypeEffect(MatugenType),
    MatugenPreferenceEffect(MatugenPreference),
    MatugenModeEffect(MatugenMode),
    MatugenContrastEffect(f64),
}

#[derive(Debug)]
pub(crate) enum ThemePickerMenuWidgetOutput {}

pub(crate) struct ThemePickerMenuWidgetInit {
    pub height: ListHeight,
}

#[derive(Debug)]
pub(crate) enum ThemePickerMenuWidgetCommandOutput {}

#[relm4::component(pub)]
impl Component for ThemePickerMenuWidgetModel {
    type CommandOutput = ThemePickerMenuWidgetCommandOutput;
    type Input = ThemePickerMenuWidgetInput;
    type Output = ThemePickerMenuWidgetOutput;
    type Init = ThemePickerMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "theme-picker-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 20,

            // Header: title on the left, light/dark filter pushed to the right.
            // Wraps the filter onto its own line when the menu is too narrow.
            gtk::FlowBox {
                add_css_class: "theme-header",
                set_orientation: gtk::Orientation::Horizontal,
                set_selection_mode: gtk::SelectionMode::None,
                // Not homogeneous: the title takes the extra width, the filter stays compact
                set_homogeneous: false,
                set_min_children_per_line: 1,
                set_max_children_per_line: 2,
                set_column_spacing: 20,
                set_row_spacing: 12,
                set_activate_on_single_click: false,

                #[name = "title_label"]
                gtk::Label {
                    add_css_class: "label-xl-bold",
                    set_label: &t!("theme-picker-color-scheme"),
                    set_hexpand: true,
                    set_xalign: 0.0,
                },

                // halign is switched at runtime: End when on the title's row,
                // Start once it wraps onto its own row (see init).
                #[name = "filter_group"]
                gtk::Box {
                    add_css_class: "linked",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_valign: gtk::Align::Center,
                    set_halign: gtk::Align::End,
                    set_overflow: gtk::Overflow::Hidden,

                    #[name = "filter_all"]
                    gtk::ToggleButton {
                        add_css_class: "ok-button-surface",
                        set_label: &ThemeFilter::All.label(),
                        #[watch]
                        #[block_signal(filter_all_handler)]
                        set_active: model.active_theme_filter == ThemeFilter::All,
                        connect_toggled[sender] => move |b| {
                            if b.is_active() {
                                sender.input(ThemePickerMenuWidgetInput::ThemeFilterSelected(ThemeFilter::All));
                            }
                        } @filter_all_handler,
                    },

                    #[name = "filter_light"]
                    gtk::ToggleButton {
                        add_css_class: "ok-button-surface",
                        set_label: &ThemeFilter::Light.label(),
                        #[watch]
                        #[block_signal(filter_light_handler)]
                        set_active: model.active_theme_filter == ThemeFilter::Light,
                        connect_toggled[sender] => move |b| {
                            if b.is_active() {
                                sender.input(ThemePickerMenuWidgetInput::ThemeFilterSelected(ThemeFilter::Light));
                            }
                        } @filter_light_handler,
                    },

                    #[name = "filter_dark"]
                    gtk::ToggleButton {
                        add_css_class: "ok-button-surface",
                        set_label: &ThemeFilter::Dark.label(),
                        #[watch]
                        #[block_signal(filter_dark_handler)]
                        set_active: model.active_theme_filter == ThemeFilter::Dark,
                        connect_toggled[sender] => move |b| {
                            if b.is_active() {
                                sender.input(ThemePickerMenuWidgetInput::ThemeFilterSelected(ThemeFilter::Dark));
                            }
                        } @filter_dark_handler,
                    },
                },
            },

            // Theme cards: wrapping grid that scrolls vertically.
            // Unless it expands, it grows with its content up to THEME_GRID_MAX_HEIGHT.
            #[name = "scroll_window"]
            gtk::ScrolledWindow {
                add_css_class: "border-surface",
                set_hexpand: true,
                set_vexpand: params.height.expand_vertically,
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_vscrollbar_policy: gtk::PolicyType::Automatic,
                set_propagate_natural_height: true,
                set_min_content_height: min_height,
                set_max_content_height: max_height,

                #[name = "flow_box"]
                gtk::FlowBox {
                    add_css_class: "wallpaper-grid",
                    set_orientation: gtk::Orientation::Horizontal,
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
                }
            },

            gtk::Label {
                add_css_class: "label-small",
                #[watch]
                set_visible: model.current_theme == Themes::Wallpaper && !matugen::is_installed(),
                set_label: &t!("theme-wallpaper-colors-needs-matugen"),
                set_xalign: 0.0,
                set_wrap: true,
                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
            },

            // Matugen options: only relevant when the theme is generated from the wallpaper
            gtk::Revealer {
                set_transition_type: gtk::RevealerTransitionType::SlideDown,
                #[watch]
                set_reveal_child: model.current_theme == Themes::Wallpaper && matugen::is_installed(),

                // Wraps like a flexbox: 4 across when there's room,
                // then 2x2, then a single column on narrow menus.
                gtk::FlowBox {
                    add_css_class: "theme-options",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_selection_mode: gtk::SelectionMode::None,
                    set_homogeneous: true,
                    set_min_children_per_line: 1,
                    set_max_children_per_line: 4,
                    set_column_spacing: 20,
                    set_row_spacing: 12,
                    set_activate_on_single_click: false,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 6,

                        gtk::Label {
                            add_css_class: "label-small",
                            set_label: &t!("theme-picker-scheme"),
                            set_xalign: 0.0,
                        },

                        #[name = "scheme_dropdown"]
                        gtk::DropDown {
                            set_width_request: 160,
                            set_hexpand: true,
                            set_model: Some(&model.matugen_types),
                            #[watch]
                            #[block_signal(type_handler)]
                            set_selected: MatugenType::all()
                                .iter()
                                .position(|k| k == &model.active_matugen_type)
                                .unwrap_or(0) as u32,
                            connect_selected_notify[sender] => move |dd| {
                                let idx = dd.selected() as usize;
                                if let Some(kind) = MatugenType::all().get(idx) {
                                    sender.input(ThemePickerMenuWidgetInput::MatugenTypeSelected(*kind));
                                }
                            } @type_handler,
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 6,

                        gtk::Label {
                            add_css_class: "label-small",
                            set_label: &t!("theme-picker-preference"),
                            set_xalign: 0.0,
                        },

                        #[name = "preference_dropdown"]
                        gtk::DropDown {
                            set_width_request: 160,
                            set_hexpand: true,
                            set_model: Some(&model.matugen_preferences),
                            #[watch]
                            #[block_signal(preference_handler)]
                            set_selected: MatugenPreference::all()
                                .iter()
                                .position(|k| k == &model.active_matugen_preference)
                                .unwrap_or(0) as u32,
                            connect_selected_notify[sender] => move |dd| {
                                let idx = dd.selected() as usize;
                                if let Some(kind) = MatugenPreference::all().get(idx) {
                                    sender.input(ThemePickerMenuWidgetInput::MatugenPreferenceSelected(*kind));
                                }
                            } @preference_handler,
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 6,

                        gtk::Label {
                            add_css_class: "label-small",
                            set_label: &t!("theme-picker-mode"),
                            set_xalign: 0.0,
                        },

                        #[name = "mode_dropdown"]
                        gtk::DropDown {
                            set_width_request: 160,
                            set_hexpand: true,
                            set_model: Some(&model.matugen_modes),
                            #[watch]
                            #[block_signal(mode_handler)]
                            set_selected: MatugenMode::all()
                                .iter()
                                .position(|k| k == &model.active_matugen_mode)
                                .unwrap_or(0) as u32,
                            connect_selected_notify[sender] => move |dd| {
                                let idx = dd.selected() as usize;
                                if let Some(kind) = MatugenMode::all().get(idx) {
                                    sender.input(ThemePickerMenuWidgetInput::MatugenModeSelected(*kind));
                                }
                            } @mode_handler,
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 6,

                        gtk::Label {
                            add_css_class: "label-small",
                            set_label: &t!("theme-picker-contrast"),
                            set_xalign: 0.0,
                        },

                        gtk::SpinButton {
                            set_width_request: 160,
                            set_hexpand: true,
                            set_range: (-1.0, 1.0),
                            set_increments: (0.1, 0.1),
                            set_digits: 2,
                            #[watch]
                            #[block_signal(matugen_contrast_handler)]
                            set_value: model.matugen_contrast,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ThemePickerMenuWidgetInput::MatugenContrastSelected(s.value()));
                            } @matugen_contrast_handler,
                        },
                    },
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().theme().theme().get();
            sender_clone.input(ThemePickerMenuWidgetInput::ThemeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let _ = config_manager().config().theme().overrides().get();
            sender_clone.input(ThemePickerMenuWidgetInput::OverridesEffect);
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let _ = custom_themes().get();
            sender_clone.input(ThemePickerMenuWidgetInput::CustomThemesEffect);
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .matugen()
                .scheme_type()
                .get();
            sender_clone.input(ThemePickerMenuWidgetInput::MatugenTypeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .theme()
                .matugen()
                .preference()
                .get();
            sender_clone.input(ThemePickerMenuWidgetInput::MatugenPreferenceEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().theme().matugen().mode().get();
            sender_clone.input(ThemePickerMenuWidgetInput::MatugenModeEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().theme().matugen().contrast().get();
            sender_clone.input(ThemePickerMenuWidgetInput::MatugenContrastEffect(
                value.get(),
            ));
        });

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

        // Store field accessors take `self` by value, so start from a fresh
        // handle for each read.
        let matugen = || config_manager().config().theme().matugen();

        let mut model = ThemePickerMenuWidgetModel {
            theme_cards: None,
            themes: Vec::new(),
            active_theme_filter: ThemeFilter::All,
            current_theme: config_manager().config().theme().theme().get_untracked(),

            matugen_preferences,
            active_matugen_preference: matugen().preference().get_untracked(),
            matugen_types,
            active_matugen_type: matugen().scheme_type().get_untracked(),
            matugen_modes,
            active_matugen_mode: matugen().mode().get_untracked(),
            matugen_contrast: matugen().contrast().get_untracked().get(),

            _effects: effects,
        };

        let min_height = min_list_height(params.height, EXPANDED_MIN_HEIGHT);
        let max_height = if params.height.expand_vertically {
            -1
        } else {
            THEME_GRID_MAX_HEIGHT.max(min_height)
        };

        let widgets = view_output!();
        close_on_click(&widgets.scheme_dropdown);
        close_on_click(&widgets.preference_dropdown);
        close_on_click(&widgets.mode_dropdown);

        // Make the three filter buttons behave like a radio group
        widgets.filter_light.set_group(Some(&widgets.filter_all));
        widgets.filter_dark.set_group(Some(&widgets.filter_all));

        // Right-align the filter while it shares a row with the title,
        // left-align it once the header FlowBox wraps it onto its own row.
        // Compares the y of the two FlowBoxChild wrappers each frame.
        let title_label = widgets.title_label.clone();
        widgets.filter_group.add_tick_callback(move |group, _| {
            let group_child = group.parent();
            let title_child = title_label.parent();
            let header = group_child.as_ref().and_then(|c| c.parent());

            if let (Some(group_child), Some(title_child), Some(header)) =
                (group_child, title_child, header)
                && let Some(g) =
                    group_child.compute_point(&header, &gtk::graphene::Point::new(0.0, 0.0))
                && let Some(t) =
                    title_child.compute_point(&header, &gtk::graphene::Point::new(0.0, 0.0))
            {
                let wrapped = g.y() > t.y() + 1.0;
                let align = if wrapped {
                    gtk::Align::Start
                } else {
                    gtk::Align::End
                };
                if group.halign() != align {
                    group.set_halign(align);
                }
            }

            gtk::glib::ControlFlow::Continue
        });

        let theme_cards = FactoryVecDeque::builder()
            .launch(widgets.flow_box.clone())
            .forward(sender.input_sender(), |msg| match msg {
                ThemeCardOutput::Selected(theme) => {
                    ThemePickerMenuWidgetInput::ThemeSelected(theme)
                }
            });

        model.theme_cards = Some(theme_cards);
        model.rebuild_cards(&widgets.flow_box);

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
            ThemePickerMenuWidgetInput::ThemeSelected(theme) => {
                self.show_selected(theme.clone());
                config_manager().update_config(|config| {
                    config.theme.theme = theme;
                });
            }
            ThemePickerMenuWidgetInput::ThemeEffect(theme) => {
                self.show_selected(theme);
            }
            ThemePickerMenuWidgetInput::OverridesEffect => {
                if let Some(theme_cards) = &self.theme_cards {
                    theme_cards.broadcast(ThemeCardInput::Refresh);
                }
                // An override can turn a dark theme light, or back.
                widgets.flow_box.invalidate_filter();
            }
            ThemePickerMenuWidgetInput::CustomThemesEffect => {
                if self.themes != Themes::available() {
                    self.rebuild_cards(&widgets.flow_box);
                } else {
                    sender.input(ThemePickerMenuWidgetInput::OverridesEffect);
                }
            }
            ThemePickerMenuWidgetInput::ThemeFilterSelected(filter) => {
                self.active_theme_filter = filter;
                self.apply_filter(&widgets.flow_box);
            }

            ThemePickerMenuWidgetInput::MatugenPreferenceSelected(preference) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.preference = preference;
                });
            }
            ThemePickerMenuWidgetInput::MatugenTypeSelected(scheme_type) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.scheme_type = scheme_type;
                });
            }
            ThemePickerMenuWidgetInput::MatugenModeSelected(mode) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.mode = mode;
                });
            }
            ThemePickerMenuWidgetInput::MatugenContrastSelected(contrast) => {
                config_manager().update_config(|config| {
                    config.theme.matugen.contrast = MatugenContrast::new(contrast);
                });
            }

            ThemePickerMenuWidgetInput::MatugenTypeEffect(matugen_type) => {
                self.active_matugen_type = matugen_type;
            }
            ThemePickerMenuWidgetInput::MatugenPreferenceEffect(preference) => {
                self.active_matugen_preference = preference;
            }
            ThemePickerMenuWidgetInput::MatugenModeEffect(matugen_mode) => {
                self.active_matugen_mode = matugen_mode;
            }
            ThemePickerMenuWidgetInput::MatugenContrastEffect(matugen_contrast) => {
                self.matugen_contrast = matugen_contrast;
            }
        }

        self.update_view(widgets, sender);
    }
}
