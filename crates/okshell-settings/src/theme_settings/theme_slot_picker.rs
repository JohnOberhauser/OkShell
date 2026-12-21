//! A custom theme's palette, for choosing the color of one role or base16 hue.
//! Picking a color saves it right away.

use crate::theme_settings::custom_theme_edit::{
    edit_theme, editable_theme, palette, palette_color,
};
use crate::theme_settings::theme_color_picker::ColorRowModel;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::schema::theme::{ColorSlot, CustomTheme, CustomThemeId};
use okshell_i18n::t;
use okshell_matugen::theme_definition::PaletteColor;
use relm4::factory::FactoryVecDeque;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct ThemeSlotPickerModel {
    id: CustomThemeId,
    slot: ColorSlot,
    rows: FactoryVecDeque<ColorRowModel>,
    palette: Vec<PaletteColor>,
    selected: Option<PaletteColor>,
    error: Option<String>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ThemeSlotPickerInput {
    Picked(PaletteColor),
    /// Only for the container tint.
    Cleared,
    ThemeEffect(Box<CustomTheme>),
}

pub(crate) struct ThemeSlotPickerInit {
    pub(crate) id: CustomThemeId,
    pub(crate) slot: ColorSlot,
}

#[relm4::component(pub(crate))]
impl Component for ThemeSlotPickerModel {
    type CommandOutput = ();
    type Input = ThemeSlotPickerInput;
    type Output = ();
    type Init = ThemeSlotPickerInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 16,

            gtk::Label {
                set_css_classes: &["label-small", "settings-error"],
                #[watch]
                set_visible: model.error.is_some(),
                #[watch]
                set_label: model.error.as_deref().unwrap_or(""),
                set_halign: gtk::Align::Start,
                set_xalign: 0.0,
                set_wrap: true,
                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
            },

            gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,
                set_visible: model.slot == ColorSlot::ContainerTint,

                gtk::Button {
                    set_css_classes: &["settings-row", "settings-nav-row"],
                    connect_clicked => ThemeSlotPickerInput::Cleared,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 16,

                        gtk::Label {
                            set_css_classes: &["label-medium", "settings-row-title"],
                            set_label: &t!("theme-container-tint-none"),
                            set_halign: gtk::Align::Start,
                            set_hexpand: true,
                        },
                        gtk::Image {
                            set_icon_name: Some("check-circle-symbolic"),
                            set_valign: gtk::Align::Center,
                            #[watch]
                            set_visible: model.selected.is_none(),
                        },
                    },
                },
            },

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
        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        let id = params.id.clone();
        effects.push(move |_| {
            if let Some(theme) = editable_theme(&id) {
                sender_clone.input(ThemeSlotPickerInput::ThemeEffect(Box::new(theme)));
            }
        });

        let rows = FactoryVecDeque::builder()
            .launch(gtk::Box::default())
            .forward(sender.input_sender(), ThemeSlotPickerInput::Picked);

        let model = ThemeSlotPickerModel {
            id: params.id,
            slot: params.slot,
            rows,
            palette: Vec::new(),
            selected: None,
            error: None,
            _effects: effects,
        };

        let rows_box = model.rows.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ThemeSlotPickerInput::Picked(color) => {
                self.error =
                    edit_theme(&self.id, |theme| theme.set_slot(self.slot, &color.name)).err();
            }
            ThemeSlotPickerInput::Cleared => {
                self.error = edit_theme(&self.id, |theme| theme.container_tint = None).err();
            }
            ThemeSlotPickerInput::ThemeEffect(theme) => {
                self.selected = theme
                    .slot(self.slot)
                    .and_then(|name| palette_color(&theme, name));
                let palette: Vec<_> = palette(&theme).collect();
                if palette == self.palette {
                    self.rows.broadcast(self.selected.clone());
                    return;
                }
                let mut guard = self.rows.guard();
                guard.clear();
                for color in &palette {
                    guard.push_back(ColorRowModel {
                        is_default: false,
                        is_selected: self.selected.as_ref() == Some(color),
                        color: color.clone(),
                    });
                }
                drop(guard);
                self.palette = palette;
            }
        }
    }
}
