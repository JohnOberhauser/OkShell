//! Config page for the processes menu widget.

use okshell_config::schema::menus::ProcessesMenuWidgetConfig;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

pub(crate) struct ProcessesConfigModel {
    config: ProcessesMenuWidgetConfig,
}

#[derive(Debug)]
pub(crate) enum ProcessesConfigInput {
    Height(u32),
}

#[derive(Debug)]
pub(crate) enum ProcessesConfigOutput {
    Changed(ProcessesMenuWidgetConfig),
}

#[relm4::component(pub(crate))]
impl Component for ProcessesConfigModel {
    type CommandOutput = ();
    type Input = ProcessesConfigInput;
    type Output = ProcessesConfigOutput;
    type Init = ProcessesMenuWidgetConfig;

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
                        set_label: &t!("menus-processes-height"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("menus-processes-height-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::SpinButton {
                    set_valign: gtk::Align::Center,
                    set_range: (100.0, 2000.0),
                    set_increments: (10.0, 50.0),
                    set_value: model.config.height as f64,
                    connect_value_changed[sender] => move |s| {
                        sender.input(ProcessesConfigInput::Height(s.value() as u32));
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
        let model = ProcessesConfigModel { config };
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ProcessesConfigInput::Height(height) => {
                self.config.height = height;
                let _ = sender.output(ProcessesConfigOutput::Changed(self.config.clone()));
            }
        }
    }
}
