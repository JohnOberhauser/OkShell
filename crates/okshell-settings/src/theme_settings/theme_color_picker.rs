//! A static theme's palette, for choosing the color of one role. Picking a color
//! applies it right away.

use crate::theme_settings::color_swatch::set_swatch_color;
use crate::theme_settings::theme_colors::RoleColor;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{ThemeRole, ThemeStoreFields, Themes};
use okshell_i18n::t;
use okshell_matugen::static_theme_mapping::theme_definition;
use okshell_matugen::theme_definition::PaletteColor;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::factory::{DynamicIndex, FactoryComponent, FactorySender, FactoryVecDeque};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct ThemeColorPickerModel {
    theme: Themes,
    role: ThemeRole,
    rows: FactoryVecDeque<ColorRowModel>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ThemeColorPickerInput {
    Picked(PaletteColor),
    /// The role's color changed, here or in the config file.
    ColorEffect(RoleColor),
}

pub(crate) struct ThemeColorPickerInit {
    pub(crate) theme: Themes,
    pub(crate) role: ThemeRole,
}

#[relm4::component(pub(crate))]
impl Component for ThemeColorPickerModel {
    type CommandOutput = ();
    type Input = ThemeColorPickerInput;
    type Output = ();
    type Init = ThemeColorPickerInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,

            #[local_ref]
            rows_box -> gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let ThemeColorPickerInit { theme, role } = params;

        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        let theme_clone = theme.clone();
        effects.push(move |_| {
            let overrides = config_manager().config().theme().overrides().get();
            if let Some(color) = RoleColor::current(&theme_clone, role, &overrides) {
                sender_clone.input(ThemeColorPickerInput::ColorEffect(color));
            }
        });

        let overrides = config_manager()
            .config()
            .theme()
            .overrides()
            .get_untracked();

        let mut rows = FactoryVecDeque::builder()
            .launch(gtk::Box::default())
            .forward(sender.input_sender(), ThemeColorPickerInput::Picked);
        if let (Some(definition), Some(role_color)) = (
            theme_definition(&theme),
            RoleColor::current(&theme, role, &overrides),
        ) {
            let mut guard = rows.guard();
            for color in definition.palette {
                guard.push_back(ColorRowModel {
                    is_default: color == role_color.default,
                    is_selected: color == role_color.current,
                    color,
                });
            }
        }

        let model = ThemeColorPickerModel {
            theme,
            role,
            rows,
            _effects: effects,
        };

        let rows_box = model.rows.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ThemeColorPickerInput::Picked(color) => {
                let (theme, role) = (self.theme.clone(), self.role);
                let is_default = theme_definition(&theme)
                    .is_some_and(|definition| *definition.default_color(role) == color);
                // Picking the default clears the override instead of storing it.
                let name = (!is_default).then_some(color.name);
                config_manager()
                    .update_config(|config| config.theme.overrides.set(theme, role, name));
            }
            ThemeColorPickerInput::ColorEffect(color) => {
                self.rows.broadcast(Some(color.current));
            }
        }
    }
}

#[derive(Debug)]
pub(super) struct ColorRowModel {
    pub(super) color: PaletteColor,
    pub(super) is_default: bool,
    pub(super) is_selected: bool,
}

#[relm4::factory(pub(super))]
impl FactoryComponent for ColorRowModel {
    type Init = ColorRowModel;
    /// The color that is now selected.
    type Input = Option<PaletteColor>;
    type Output = PaletteColor;
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &["settings-row", "settings-nav-row"],
            connect_clicked[sender, color = self.color.clone()] => move |_| {
                let _ = sender.output(color.clone());
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                #[name = "swatch"]
                gtk::DrawingArea {
                    add_css_class: "settings-color-swatch",
                    set_size_request: (24, 24),
                    set_valign: gtk::Align::Center,
                    set_overflow: gtk::Overflow::Hidden,
                },

                gtk::Label {
                    set_css_classes: &["label-medium", "settings-row-title"],
                    set_label: &self.color.label(),
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                },

                gtk::Label {
                    set_css_classes: &["label-small", "settings-row-subtitle"],
                    set_label: &t!("theme-colors-default"),
                    set_valign: gtk::Align::Center,
                    set_visible: self.is_default,
                },

                gtk::Image {
                    set_icon_name: Some("check-circle-symbolic"),
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_visible: self.is_selected,
                },
            },
        }
    }

    fn init_model(row: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        row
    }

    fn init_widgets(
        &mut self,
        _index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &gtk::Widget,
        sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let widgets = view_output!();
        set_swatch_color(&widgets.swatch, &self.color.hex);
        widgets
    }

    fn update(&mut self, selected: Self::Input, _sender: FactorySender<Self>) {
        self.is_selected = selected.as_ref() == Some(&self.color);
    }
}
