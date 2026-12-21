//! Lists the roles a static theme picks by hand and the palette color each one
//! uses. Clicking a role opens the palette.

use crate::settings_navigator::SettingsNavigator;
use crate::theme_settings::color_swatch::set_swatch_color;
use crate::theme_settings::theme_color_picker::{ThemeColorPickerInit, ThemeColorPickerModel};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{ThemeOverrides, ThemeRole, ThemeStoreFields, Themes};
use okshell_i18n::t;
use okshell_matugen::static_theme_mapping::theme_definition;
use okshell_matugen::theme_roles::PaletteColor;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::factory::{DynamicIndex, FactoryComponent, FactorySender, FactoryVecDeque};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct ThemeColorsModel {
    theme: Themes,
    navigator: SettingsNavigator,
    rows: FactoryVecDeque<RoleRowModel>,
    has_overrides: bool,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ThemeColorsInput {
    OpenRole(ThemeRole),
    ResetAll,
    OverridesEffect(ThemeOverrides),
}

pub(crate) struct ThemeColorsInit {
    pub(crate) theme: Themes,
    pub(crate) navigator: SettingsNavigator,
}

#[relm4::component(pub(crate))]
impl Component for ThemeColorsModel {
    type CommandOutput = ();
    type Input = ThemeColorsInput;
    type Output = ();
    type Init = ThemeColorsInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 16,

            gtk::Label {
                set_css_classes: &["label-small", "settings-section-note"],
                set_label: &t!("theme-colors-note"),
                set_halign: gtk::Align::Start,
                set_xalign: 0.0,
                set_wrap: true,
                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
            },

            #[local_ref]
            rows_box -> gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,
            },

            gtk::Button {
                set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                set_label: &t!("theme-colors-reset-all"),
                set_halign: gtk::Align::End,
                #[watch]
                set_sensitive: model.has_overrides,
                connect_clicked => ThemeColorsInput::ResetAll,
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
            let overrides = config_manager().config().theme().overrides().get();
            sender_clone.input(ThemeColorsInput::OverridesEffect(overrides));
        });

        let overrides = config_manager()
            .config()
            .theme()
            .overrides()
            .get_untracked();

        let mut rows = FactoryVecDeque::builder()
            .launch(gtk::Box::default())
            .forward(sender.input_sender(), ThemeColorsInput::OpenRole);
        {
            let mut guard = rows.guard();
            for role in ThemeRole::all() {
                if let Some(color) = RoleColor::current(&params.theme, *role, &overrides) {
                    guard.push_back((*role, color));
                }
            }
        }

        let model = ThemeColorsModel {
            has_overrides: overrides.for_theme(&params.theme).is_some(),
            theme: params.theme,
            navigator: params.navigator,
            rows,
            _effects: effects,
        };

        let rows_box = model.rows.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ThemeColorsInput::OpenRole(role) => {
                let page = ThemeColorPickerModel::builder()
                    .launch(ThemeColorPickerInit {
                        theme: self.theme,
                        role,
                    })
                    .detach();
                self.navigator
                    .push_controller(&role.label(), Some(&self.theme.label()), page);
            }
            ThemeColorsInput::ResetAll => {
                let theme = self.theme;
                config_manager().update_config(|config| config.theme.overrides.reset(&theme));
            }
            ThemeColorsInput::OverridesEffect(overrides) => {
                self.has_overrides = overrides.for_theme(&self.theme).is_some();
                for (index, role) in ThemeRole::all().iter().enumerate() {
                    if let Some(color) = RoleColor::current(&self.theme, *role, &overrides) {
                        self.rows.send(index, color);
                    }
                }
            }
        }
    }
}

/// The color a role uses now, and the one it uses by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RoleColor {
    pub(super) current: &'static PaletteColor,
    pub(super) default: &'static PaletteColor,
}

impl RoleColor {
    /// `None` if `theme` has no fixed palette. Overrides naming an unknown color
    /// count as not set, as they do when the theme is applied.
    pub(super) fn current(
        theme: &Themes,
        role: ThemeRole,
        overrides: &ThemeOverrides,
    ) -> Option<Self> {
        let definition = theme_definition(theme)?;
        let default = definition.default_color(role)?;
        let current = overrides
            .get(theme, role)
            .and_then(|name| definition.palette_color(name))
            .unwrap_or(default);
        Some(Self { current, default })
    }

    fn label(&self) -> String {
        if self.current == self.default {
            self.current.label()
        } else {
            t!(
                "theme-colors-customized",
                color = self.current.label(),
                default = self.default.label()
            )
        }
    }
}

#[derive(Debug)]
struct RoleRowModel {
    role: ThemeRole,
    color: RoleColor,
}

#[relm4::factory]
impl FactoryComponent for RoleRowModel {
    type Init = (ThemeRole, RoleColor);
    type Input = RoleColor;
    type Output = ThemeRole;
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &["settings-row", "settings-nav-row"],
            connect_clicked[sender, role = self.role] => move |_| {
                let _ = sender.output(role);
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
                        set_label: &self.role.label(),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &self.role.description(),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Label {
                    set_css_classes: &["label-small", "settings-row-subtitle"],
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_label: &self.color.label(),
                },

                #[name = "swatch"]
                gtk::DrawingArea {
                    add_css_class: "settings-color-swatch",
                    set_size_request: (24, 24),
                    set_valign: gtk::Align::Center,
                    set_overflow: gtk::Overflow::Hidden,
                },

                gtk::Image {
                    set_icon_name: Some("menu-right-symbolic"),
                    set_valign: gtk::Align::Center,
                },
            },
        }
    }

    fn init_model(
        (role, color): Self::Init,
        _index: &DynamicIndex,
        _sender: FactorySender<Self>,
    ) -> Self {
        Self { role, color }
    }

    fn init_widgets(
        &mut self,
        _index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &gtk::Widget,
        sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let widgets = view_output!();
        set_swatch_color(&widgets.swatch, self.color.current.hex);
        widgets
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        color: Self::Input,
        sender: FactorySender<Self>,
    ) {
        if color == self.color {
            return;
        }
        self.color = color;
        set_swatch_color(&widgets.swatch, color.current.hex);
        self.update_view(widgets, sender);
    }
}
