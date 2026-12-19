use okshell_config::schema::bars::{BarToggleAction, BarToggleConfig};
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct BarToggleConfigModel {
    config: BarToggleConfig,
}

#[derive(Debug)]
pub(crate) enum BarToggleConfigInput {
    ActionChanged(BarToggleAction),
    ExcludeHiddenByDefaultChanged(bool),
}

#[derive(Debug)]
pub(crate) enum BarToggleConfigOutput {
    Changed(BarToggleConfig),
}

#[relm4::component(pub(crate))]
impl Component for BarToggleConfigModel {
    type CommandOutput = ();
    type Input = BarToggleConfigInput;
    type Output = BarToggleConfigOutput;
    type Init = BarToggleConfig;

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
                        set_label: &t!("bar-toggle-action"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-toggle-action-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::DropDown::new(
                    Some(BarToggleAction::display_names().into_iter().collect::<gtk::StringList>()),
                    gtk::Expression::NONE,
                ) {
                    set_width_request: 200,
                    set_valign: gtk::Align::Center,
                    set_selected: model.config.action.to_index(),
                    connect_selected_notify[sender] => move |d| {
                        let action = BarToggleAction::from_index(d.selected());
                        sender.input(BarToggleConfigInput::ActionChanged(action));
                    },
                },
            },

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,
                #[watch]
                set_sensitive: model.config.action.affects_all_bars(),

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("bar-toggle-skip-bars-hidden-by-default"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-toggle-skip-bars-hidden-by-default-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_active: model.config.exclude_hidden_by_default,
                    connect_active_notify[sender] => move |s| {
                        sender.input(BarToggleConfigInput::ExcludeHiddenByDefaultChanged(s.is_active()));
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
        let model = BarToggleConfigModel { config };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            BarToggleConfigInput::ActionChanged(action) => {
                if self.config.action == action {
                    return;
                }
                self.config.action = action;
            }
            BarToggleConfigInput::ExcludeHiddenByDefaultChanged(exclude) => {
                if self.config.exclude_hidden_by_default == exclude {
                    return;
                }
                self.config.exclude_hidden_by_default = exclude;
            }
        }
        let _ = sender.output(BarToggleConfigOutput::Changed(self.config.clone()));
    }
}
