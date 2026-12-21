//! Edits one palette color of a custom theme.

use crate::settings_navigator::SettingsNavigator;
use crate::theme_settings::color_plane::{ColorPlaneInput, ColorPlaneModel, ColorPlaneOutput};
use crate::theme_settings::color_swatch::set_swatch_color;
use crate::theme_settings::custom_theme_edit::{edit_theme, editable_theme, palette_color};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::schema::theme::{
    ColorSlot, CustomTheme, CustomThemeId, RenameColorError, normalize_hex,
};
use okshell_i18n::t;
use okshell_matugen::theme_definition::PaletteColor;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

#[derive(Debug)]
pub(crate) struct PaletteColorEditorModel {
    id: CustomThemeId,
    color: PaletteColor,
    /// Everything that uses the color, for display. Empty if nothing does.
    uses: String,
    plane: Controller<ColorPlaneModel>,
    error: Option<String>,
    navigator: SettingsNavigator,
    /// The color is gone and the page is closing.
    closed: bool,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum PaletteColorEditorInput {
    NameEntered,
    HexEntered,
    Preview(String),
    Picked(String),
    Delete,
    ThemeEffect(Box<CustomTheme>),
}

pub(crate) struct PaletteColorEditorInit {
    pub(crate) id: CustomThemeId,
    pub(crate) color: PaletteColor,
    pub(crate) navigator: SettingsNavigator,
}

#[relm4::component(pub(crate))]
impl Component for PaletteColorEditorModel {
    type CommandOutput = ();
    type Input = PaletteColorEditorInput;
    type Output = ();
    type Init = PaletteColorEditorInit;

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

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 16,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("theme-editor-name"),
                        set_halign: gtk::Align::Start,
                        set_hexpand: true,
                    },
                    #[name = "name_entry"]
                    gtk::Entry {
                        add_css_class: "ok-entry-with-border",
                        set_valign: gtk::Align::Center,
                        set_width_chars: 24,
                        connect_activate => PaletteColorEditorInput::NameEntered,
                        add_controller = gtk::EventControllerFocus {
                            connect_leave[sender] => move |_| {
                                sender.input(PaletteColorEditorInput::NameEntered);
                            },
                        },
                    },
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 16,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("theme-editor-hex"),
                        set_halign: gtk::Align::Start,
                        set_hexpand: true,
                    },
                    #[name = "swatch"]
                    gtk::DrawingArea {
                        add_css_class: "settings-color-swatch",
                        set_size_request: (24, 24),
                        set_valign: gtk::Align::Center,
                        set_overflow: gtk::Overflow::Hidden,
                    },
                    #[name = "hex_entry"]
                    gtk::Entry {
                        add_css_class: "ok-entry-with-border",
                        set_valign: gtk::Align::Center,
                        set_width_chars: 24,
                        connect_activate => PaletteColorEditorInput::HexEntered,
                        add_controller = gtk::EventControllerFocus {
                            connect_leave[sender] => move |_| {
                                sender.input(PaletteColorEditorInput::HexEntered);
                            },
                        },
                    },
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Vertical,

                    #[local_ref]
                    plane_widget -> gtk::Box {},
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Label {
                    set_css_classes: &["label-small", "settings-section-note"],
                    #[watch]
                    set_label: &if model.uses.is_empty() {
                        t!("theme-editor-unused")
                    } else {
                        t!("theme-editor-delete-color-used", uses = model.uses.as_str())
                    },
                    set_hexpand: true,
                    set_halign: gtk::Align::Start,
                    set_xalign: 0.0,
                    set_wrap: true,
                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                    set_label: &t!("theme-editor-delete-color"),
                    set_valign: gtk::Align::Start,
                    #[watch]
                    set_sensitive: model.uses.is_empty(),
                    connect_clicked => PaletteColorEditorInput::Delete,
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
        let id = params.id.clone();
        effects.push(move |_| {
            if let Some(theme) = editable_theme(&id) {
                sender_clone.input(PaletteColorEditorInput::ThemeEffect(Box::new(theme)));
            }
        });

        let plane = ColorPlaneModel::builder()
            .launch(params.color.hex.clone())
            .forward(sender.input_sender(), |output| match output {
                ColorPlaneOutput::Preview(hex) => PaletteColorEditorInput::Preview(hex),
                ColorPlaneOutput::Picked(hex) => PaletteColorEditorInput::Picked(hex),
            });

        let model = PaletteColorEditorModel {
            id: params.id,
            color: params.color,
            uses: String::new(),
            plane,
            error: None,
            navigator: params.navigator,
            closed: false,
            _effects: effects,
        };

        let plane_widget = model.plane.widget();
        let widgets = view_output!();
        widgets.name_entry.set_text(&model.color.label());
        model.show_color(&widgets);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        // The entries lose focus, and so report their text, while the page closes.
        if self.closed {
            return;
        }
        match message {
            PaletteColorEditorInput::NameEntered => {
                let text = widgets.name_entry.text();
                if text == self.color.label() {
                    self.error = None;
                } else {
                    self.rename(&text);
                    if self.error.is_none() {
                        widgets.name_entry.set_text(&self.color.label());
                    }
                }
            }
            PaletteColorEditorInput::HexEntered => {
                let text = widgets.hex_entry.text();
                if text == self.color.hex {
                    self.error = None;
                } else {
                    match normalize_hex(&text) {
                        Some(hex) => self.set_hex(hex),
                        None => self.error = Some(t!("theme-editor-invalid-hex")),
                    }
                    if self.error.is_none() {
                        self.show_color(widgets);
                    }
                }
            }
            PaletteColorEditorInput::Preview(hex) => {
                set_swatch_color(&widgets.swatch, &hex);
                widgets.hex_entry.set_text(&hex);
            }
            PaletteColorEditorInput::Picked(hex) => {
                self.set_hex(hex);
                self.show_color(widgets);
            }
            PaletteColorEditorInput::Delete => {
                let mut removed = false;
                self.error = edit_theme(&self.id, |theme| {
                    removed = theme.remove_color(&self.color.name);
                })
                .err();
                if self.error.is_none() && removed {
                    self.close();
                }
            }
            PaletteColorEditorInput::ThemeEffect(theme) => {
                let Some(color) = palette_color(&theme, &self.color.name) else {
                    // Removed or renamed in the file.
                    self.close();
                    return;
                };
                self.uses = theme
                    .uses(&color.name)
                    .iter()
                    .map(ColorSlot::label)
                    .collect::<Vec<_>>()
                    .join(", ");
                // Leave what the user is typing alone unless the color changed.
                if color != self.color {
                    self.color = color;
                    self.show_color(widgets);
                }
            }
        }
        self.update_view(widgets, sender);
    }
}

impl PaletteColorEditorModel {
    fn show_color(&self, widgets: &PaletteColorEditorModelWidgets) {
        set_swatch_color(&widgets.swatch, &self.color.hex);
        widgets.hex_entry.set_text(&self.color.hex);
        self.plane
            .emit(ColorPlaneInput::SetHex(self.color.hex.clone()));
    }

    fn rename(&mut self, name: &str) {
        let mut result = Ok(self.color.name.clone());
        self.error = edit_theme(&self.id, |theme| {
            result = theme.rename_color(&self.color.name, name);
        })
        .err();
        match result {
            Ok(name) if self.error.is_none() => self.color.name = name,
            Ok(_) => {}
            Err(RenameColorError::Empty) => self.error = Some(t!("theme-editor-name-empty")),
            Err(RenameColorError::Taken) => self.error = Some(t!("theme-editor-name-taken")),
        }
    }

    fn set_hex(&mut self, hex: String) {
        self.error = edit_theme(&self.id, |theme| {
            if let Some(color) = theme.palette.get_mut(&self.color.name) {
                color.clone_from(&hex);
            }
        })
        .err();
        if self.error.is_none() {
            self.color.hex = hex;
        }
    }

    fn close(&mut self) {
        self.closed = true;
        self.navigator.pop();
    }
}
