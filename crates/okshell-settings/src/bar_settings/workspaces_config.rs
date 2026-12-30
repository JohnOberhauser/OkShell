use okshell_config::schema::bars::WorkspacesConfig;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::collections::HashSet;

#[derive(Debug)]
pub struct WorkspacesConfigModel {
    config: WorkspacesConfig,
    fonts: gtk::StringList,
}

#[derive(Debug)]
pub enum WorkspacesConfigInput {
    FontSelected(Option<String>),
    UseLettersChanged(bool),
    AllMonitorsChanged(bool),
}

#[derive(Debug)]
pub enum WorkspacesConfigOutput {
    Changed(WorkspacesConfig),
}

#[relm4::component(pub)]
impl Component for WorkspacesConfigModel {
    type CommandOutput = ();
    type Input = WorkspacesConfigInput;
    type Output = WorkspacesConfigOutput;
    type Init = WorkspacesConfig;

    view! {
        #[root]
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
                        set_label: &t!("bar-workspaces-font"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-workspaces-font-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::DropDown {
                    set_width_request: 200,
                    set_valign: gtk::Align::Center,
                    set_model: Some(&model.fonts),
                    set_enable_search: true,
                    set_expression: Some(&gtk::PropertyExpression::new(
                        gtk::StringObject::static_type(),
                        None::<gtk::Expression>,
                        "string",
                    )),
                    // Set before connecting so init doesn't emit a change.
                    set_selected: model.selected_index(),
                    connect_selected_notify[sender] => move |dd| {
                        let selected = dd.selected_item()
                            .and_downcast::<gtk::StringObject>()
                            .map(|s| s.string().to_string());
                        sender.input(WorkspacesConfigInput::FontSelected(selected));
                    },
                },
            },

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,
                // Only matters when numbers are shown, i.e. a font is set.
                #[watch]
                set_sensitive: !model.config.font.trim().is_empty(),

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("bar-workspaces-use-letters"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-workspaces-use-letters-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    // Set before connecting so init doesn't emit a change.
                    set_active: model.config.use_letters,
                    connect_active_notify[sender] => move |s| {
                        sender.input(WorkspacesConfigInput::UseLettersChanged(s.is_active()));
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
                        set_label: &t!("bar-workspaces-all-monitors"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-workspaces-all-monitors-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    // Set before connecting so init doesn't emit a change.
                    set_active: model.config.all_monitors,
                    connect_active_notify[sender] => move |s| {
                        sender.input(WorkspacesConfigInput::AllMonitorsChanged(s.is_active()));
                    },
                },
            },
        }
    }

    fn init(
        config: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let available = available_fonts();
        // The first entry maps to an empty `font`, which shows icons.
        let none_label = t!("common-none");
        let mut entries: Vec<&str> = Vec::with_capacity(available.len() + 2);
        entries.push(&none_label);

        // Keep a hand-written value (e.g. "JetBrains Mono Bold 11") selectable
        // instead of silently showing the "(none)" entry.
        let current = config.font.trim();
        if !current.is_empty() && !available.iter().any(|f| f == current) {
            entries.push(current);
        }
        entries.extend(available.iter().map(String::as_str));

        let fonts = gtk::StringList::new(&entries);
        let model = WorkspacesConfigModel { config, fonts };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            WorkspacesConfigInput::FontSelected(font) => {
                let none_label = t!("common-none");
                self.config.font = match font.as_deref().filter(|f| *f != none_label) {
                    None => String::new(),
                    Some(font) => font.to_string(),
                };
            }
            WorkspacesConfigInput::UseLettersChanged(use_letters) => {
                self.config.use_letters = use_letters;
            }
            WorkspacesConfigInput::AllMonitorsChanged(all_monitors) => {
                self.config.all_monitors = all_monitors;
            }
        }
        let _ = sender.output(WorkspacesConfigOutput::Changed(self.config.clone()));
    }
}

impl WorkspacesConfigModel {
    fn selected_index(&self) -> u32 {
        let current = self.config.font.trim();
        if current.is_empty() {
            return 0;
        }
        (0..self.fonts.n_items())
            .find(|&i| self.fonts.string(i).as_deref() == Some(current))
            .unwrap_or(0)
    }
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

    let mut families = HashSet::new();
    for font_pattern in font_set.iter() {
        if let Ok(family) = font_pattern.get_string(fontconfig::FC_FAMILY) {
            families.insert(family.to_string());
        }
    }

    let mut families: Vec<_> = families.into_iter().collect();
    families.sort();
    families
}
