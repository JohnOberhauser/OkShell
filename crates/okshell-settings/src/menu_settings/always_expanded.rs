//! Config page for menu widgets that can be pinned open (network, Bluetooth).

use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub struct AlwaysExpandedConfigModel {
    always_expanded: bool,
}

#[derive(Debug)]
pub enum AlwaysExpandedConfigInput {
    Changed(bool),
}

#[derive(Debug)]
pub enum AlwaysExpandedConfigOutput {
    Changed(bool),
}

#[relm4::component(pub)]
impl Component for AlwaysExpandedConfigModel {
    type CommandOutput = ();
    type Input = AlwaysExpandedConfigInput;
    type Output = AlwaysExpandedConfigOutput;
    type Init = bool;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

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
                            set_label: &t!("menus-always-expanded"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!("menus-always-expanded-description"),
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                        },
                    },

                    gtk::Switch {
                        set_valign: gtk::Align::Center,
                        set_active: model.always_expanded,
                        connect_active_notify[sender] => move |s| {
                            sender.input(AlwaysExpandedConfigInput::Changed(s.is_active()));
                        },
                    },
                },
            },
        }
    }

    fn init(
        always_expanded: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = AlwaysExpandedConfigModel { always_expanded };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            AlwaysExpandedConfigInput::Changed(value) => {
                if self.always_expanded == value {
                    return;
                }
                self.always_expanded = value;
                let _ = sender.output(AlwaysExpandedConfigOutput::Changed(value));
            }
        }
    }
}
