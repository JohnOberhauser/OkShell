//! Edits a custom theme: its name, palette, and which color is used where.
//! Every change is saved to the theme's file right away.

use crate::settings_navigator::SettingsNavigator;
use crate::theme_settings::color_link_row::{ColorLink, ColorLinkRow, show_links};
use crate::theme_settings::custom_theme_edit::{
    edit_theme, editable_theme, palette, palette_color,
};
use crate::theme_settings::palette_color_editor::{
    PaletteColorEditorInit, PaletteColorEditorModel,
};
use crate::theme_settings::theme_slot_picker::{ThemeSlotPickerInit, ThemeSlotPickerModel};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::theme::{
    Base16Hue, ColorSlot, CustomTheme, CustomThemeId, ThemeRole, Themes,
};
use okshell_i18n::t;
use relm4::factory::FactoryVecDeque;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::path::Path;
use tracing::error;

/// What a new palette color starts as.
const NEW_COLOR: &str = "#808080";

#[derive(Debug)]
pub(crate) struct ThemeEditorModel {
    id: CustomThemeId,
    theme: CustomTheme,
    navigator: SettingsNavigator,
    palette_rows: FactoryVecDeque<ColorLinkRow>,
    role_rows: FactoryVecDeque<ColorLinkRow>,
    hue_rows: FactoryVecDeque<ColorLinkRow>,
    /// Mistakes in the file, one per line.
    problems: String,
    error: Option<String>,
    confirming_delete: bool,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ThemeEditorInput {
    NameEntered,
    OpenColor(usize),
    AddColor,
    OpenRole(usize),
    OpenHue(usize),
    DeleteClicked,
    DeleteCanceled,
    DeleteConfirmed,
    ThemeEffect(Box<CustomTheme>),
    ProblemsEffect(String),
}

pub(crate) struct ThemeEditorInit {
    pub(crate) id: CustomThemeId,
    pub(crate) theme: CustomTheme,
    pub(crate) navigator: SettingsNavigator,
}

#[relm4::component(pub(crate))]
impl Component for ThemeEditorModel {
    type CommandOutput = ();
    type Input = ThemeEditorInput;
    type Output = ();
    type Init = ThemeEditorInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 24,

            gtk::Label {
                set_css_classes: &["label-small", "settings-error"],
                #[watch]
                set_visible: model.error.is_some() || !model.problems.is_empty(),
                #[watch]
                set_label: model.error.as_deref().unwrap_or(&model.problems),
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

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_hexpand: true,
                        set_valign: gtk::Align::Center,

                        gtk::Label {
                            set_css_classes: &["label-medium", "settings-row-title"],
                            set_label: &t!("theme-editor-name"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!(
                                "theme-editor-file",
                                path = display_path(&custom_themes().path(&model.id))
                            ),
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_wrap_mode: gtk::pango::WrapMode::WordChar,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                        },
                    },
                    #[name = "name_entry"]
                    gtk::Entry {
                        add_css_class: "ok-entry-with-border",
                        set_valign: gtk::Align::Center,
                        set_width_chars: 24,
                        set_placeholder_text: Some(model.id.as_str()),
                        connect_activate => ThemeEditorInput::NameEntered,
                        add_controller = gtk::EventControllerFocus {
                            connect_leave[sender] => move |_| {
                                sender.input(ThemeEditorInput::NameEntered);
                            },
                        },
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 16,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("theme-editor-palette"),
                        set_halign: gtk::Align::Start,
                        set_hexpand: true,
                    },
                    gtk::Button {
                        set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                        set_label: &t!("theme-editor-add-color"),
                        set_valign: gtk::Align::Center,
                        connect_clicked => ThemeEditorInput::AddColor,
                    },
                },
                gtk::Label {
                    set_css_classes: &["label-small", "settings-section-note"],
                    set_label: &t!("theme-editor-palette-note"),
                    set_halign: gtk::Align::Start,
                    set_xalign: 0.0,
                    set_wrap: true,
                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                },
                #[local_ref]
                palette_box -> gtk::Box {
                    add_css_class: "settings-group",
                    set_orientation: gtk::Orientation::Vertical,
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-large-bold", "settings-section-title"],
                    set_label: &t!("theme-editor-roles"),
                    set_halign: gtk::Align::Start,
                },
                gtk::Label {
                    set_css_classes: &["label-small", "settings-section-note"],
                    set_label: &t!("theme-colors-note"),
                    set_halign: gtk::Align::Start,
                    set_xalign: 0.0,
                    set_wrap: true,
                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                },
                #[local_ref]
                role_box -> gtk::Box {
                    add_css_class: "settings-group",
                    set_orientation: gtk::Orientation::Vertical,
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-large-bold", "settings-section-title"],
                    set_label: &t!("theme-editor-base16"),
                    set_halign: gtk::Align::Start,
                },
                gtk::Label {
                    set_css_classes: &["label-small", "settings-section-note"],
                    set_label: &t!("theme-editor-base16-note"),
                    set_halign: gtk::Align::Start,
                    set_xalign: 0.0,
                    set_wrap: true,
                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                },
                #[local_ref]
                hue_box -> gtk::Box {
                    add_css_class: "settings-group",
                    set_orientation: gtk::Orientation::Vertical,
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-medium", "settings-row-title"],
                    set_label: &t!("theme-editor-delete-confirm"),
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    set_wrap: true,
                    #[watch]
                    set_visible: model.confirming_delete,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                    set_label: &t!("common-cancel"),
                    #[watch]
                    set_visible: model.confirming_delete,
                    connect_clicked => ThemeEditorInput::DeleteCanceled,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-primary"],
                    set_label: &t!("common-delete"),
                    #[watch]
                    set_visible: model.confirming_delete,
                    connect_clicked => ThemeEditorInput::DeleteConfirmed,
                },
                gtk::Button {
                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                    set_label: &t!("theme-editor-delete"),
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    #[watch]
                    set_visible: !model.confirming_delete,
                    connect_clicked => ThemeEditorInput::DeleteClicked,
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
                sender_clone.input(ThemeEditorInput::ThemeEffect(Box::new(theme)));
            }
        });
        let sender_clone = sender.clone();
        let id = params.id.clone();
        effects.push(move |_| {
            let problems = custom_themes().problems();
            let problems = problems.get(&id).map(|p| p.join("\n")).unwrap_or_default();
            sender_clone.input(ThemeEditorInput::ProblemsEffect(problems));
        });

        let rows = |open: fn(usize) -> ThemeEditorInput| {
            FactoryVecDeque::builder()
                .launch(gtk::Box::default())
                .forward(sender.input_sender(), open)
        };

        let mut model = ThemeEditorModel {
            id: params.id,
            theme: params.theme,
            navigator: params.navigator,
            palette_rows: rows(ThemeEditorInput::OpenColor),
            role_rows: rows(ThemeEditorInput::OpenRole),
            hue_rows: rows(ThemeEditorInput::OpenHue),
            problems: String::new(),
            error: None,
            confirming_delete: false,
            _effects: effects,
        };
        model.show_rows();

        let palette_box = model.palette_rows.widget();
        let role_box = model.role_rows.widget();
        let hue_box = model.hue_rows.widget();
        let widgets = view_output!();
        widgets
            .name_entry
            .set_text(model.theme.name.as_deref().unwrap_or(""));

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
            ThemeEditorInput::NameEntered => {
                let text = widgets.name_entry.text();
                let name = Some(text.trim().to_string()).filter(|name| !name.is_empty());
                if name != self.theme.name {
                    self.error = edit_theme(&self.id, |theme| theme.name.clone_from(&name)).err();
                }
            }
            ThemeEditorInput::OpenColor(index) => {
                let name = self.theme.palette.get_index(index).map(|(name, _)| name);
                if let Some(name) = name.cloned() {
                    self.open_color(&name);
                }
            }
            ThemeEditorInput::AddColor => {
                let mut name = String::new();
                self.error = edit_theme(&self.id, |theme| {
                    name = theme.add_color(NEW_COLOR);
                    self.theme = theme.clone();
                })
                .err();
                if self.error.is_none() {
                    self.show_rows();
                    self.open_color(&name);
                }
            }
            ThemeEditorInput::OpenRole(index) => {
                if let Some(slot) = role_slots().nth(index) {
                    self.open_slot(slot);
                }
            }
            ThemeEditorInput::OpenHue(index) => {
                if let Some(hue) = Base16Hue::all().get(index) {
                    self.open_slot(ColorSlot::Base16(*hue));
                }
            }
            ThemeEditorInput::DeleteClicked => self.confirming_delete = true,
            ThemeEditorInput::DeleteCanceled => self.confirming_delete = false,
            ThemeEditorInput::DeleteConfirmed => {
                self.confirming_delete = false;
                match custom_themes().delete(&self.id) {
                    Ok(()) => {
                        // Selecting another theme also closes this page.
                        let deleted = Themes::Custom(self.id.clone());
                        config_manager().update_config(|config| {
                            config.theme.overrides.reset(&deleted);
                            if config.theme.theme == deleted {
                                config.theme.theme = Themes::Default;
                            }
                        });
                        custom_themes().reload();
                    }
                    Err(e) => {
                        error!("failed to delete {}: {e}", self.id);
                        self.error = Some(t!("theme-editor-delete-failed", error = e.to_string()));
                    }
                }
            }
            ThemeEditorInput::ThemeEffect(theme) => {
                // Leave what the user is typing alone unless the name changed.
                if theme.name != self.theme.name {
                    widgets
                        .name_entry
                        .set_text(theme.name.as_deref().unwrap_or(""));
                }
                self.theme = *theme;
                self.show_rows();
            }
            ThemeEditorInput::ProblemsEffect(problems) => {
                self.problems = problems;
                self.error = None;
            }
        }
        self.update_view(widgets, sender);
    }
}

impl ThemeEditorModel {
    fn show_rows(&mut self) {
        let theme = &self.theme;
        let palette_links = palette(theme)
            .map(|color| {
                let uses: Vec<_> = theme
                    .uses(&color.name)
                    .iter()
                    .map(ColorSlot::label)
                    .collect();
                ColorLink {
                    title: color.label(),
                    subtitle: if uses.is_empty() {
                        t!("theme-editor-unused")
                    } else {
                        uses.join(", ")
                    },
                    value: color.hex.clone(),
                    hex: Some(color.hex),
                }
            })
            .collect();
        let slot_link = |slot: ColorSlot| {
            let color = theme.slot(slot).and_then(|name| palette_color(theme, name));
            ColorLink {
                title: slot.label(),
                subtitle: match slot {
                    ColorSlot::Role(role) => role.description(),
                    ColorSlot::ContainerTint => t!("theme-container-tint-description"),
                    ColorSlot::Base16(_) => String::new(),
                },
                value: match &color {
                    Some(color) => color.label(),
                    None => t!("theme-container-tint-none"),
                },
                hex: color.map(|color| color.hex),
            }
        };
        let role_links = role_slots().map(slot_link).collect();
        let hue_links = Base16Hue::all()
            .iter()
            .map(|hue| slot_link(ColorSlot::Base16(*hue)))
            .collect();

        show_links(&mut self.palette_rows, palette_links);
        show_links(&mut self.role_rows, role_links);
        show_links(&mut self.hue_rows, hue_links);
    }

    fn open_color(&self, name: &str) {
        let Some(color) = palette_color(&self.theme, name) else {
            return;
        };
        let page = PaletteColorEditorModel::builder()
            .launch(PaletteColorEditorInit {
                id: self.id.clone(),
                color,
                navigator: self.navigator.clone(),
            })
            .detach();
        self.navigator
            .push_controller(&t!("theme-editor-edit-color"), Some(&self.name()), page);
    }

    fn open_slot(&self, slot: ColorSlot) {
        let page = ThemeSlotPickerModel::builder()
            .launch(ThemeSlotPickerInit {
                id: self.id.clone(),
                slot,
            })
            .detach();
        self.navigator
            .push_controller(&slot.label(), Some(&self.name()), page);
    }

    fn name(&self) -> String {
        Themes::Custom(self.id.clone()).label()
    }
}

/// The slots in the "Roles" section, in order.
fn role_slots() -> impl Iterator<Item = ColorSlot> {
    ThemeRole::all()
        .iter()
        .map(|role| ColorSlot::Role(*role))
        .chain([ColorSlot::ContainerTint])
}

/// `path` with the home directory shortened to `~`.
fn display_path(path: &Path) -> String {
    match dirs::home_dir().and_then(|home| path.strip_prefix(home).ok().map(Path::to_path_buf)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}
