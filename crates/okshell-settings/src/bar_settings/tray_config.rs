use okshell_config::schema::bars::TrayConfig;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub struct TrayConfigModel {
    config: TrayConfig,
}

#[derive(Debug)]
pub enum TrayConfigInput {
    AlwaysExpandedChanged(bool),
    ReverseExpandDirectionChanged(bool),
}

#[derive(Debug)]
pub enum TrayConfigOutput {
    Changed(TrayConfig),
}

#[relm4::component(pub)]
impl Component for TrayConfigModel {
    type CommandOutput = ();
    type Input = TrayConfigInput;
    type Output = TrayConfigOutput;
    type Init = TrayConfig;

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
                        set_label: &t!("bar-tray-always-expanded"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-tray-always-expanded-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_active: model.config.always_expanded,
                    connect_active_notify[sender] => move |s| {
                        sender.input(TrayConfigInput::AlwaysExpandedChanged(s.is_active()));
                    },
                },
            },

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,
                // Nothing expands when the items are always shown.
                #[watch]
                set_sensitive: !model.config.always_expanded,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("bar-tray-reverse-expand-direction"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-tray-reverse-expand-direction-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_active: model.config.reverse_expand_direction,
                    connect_active_notify[sender] => move |s| {
                        sender.input(TrayConfigInput::ReverseExpandDirectionChanged(s.is_active()));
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
        let model = TrayConfigModel { config };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            TrayConfigInput::AlwaysExpandedChanged(always_expanded) => {
                if self.config.always_expanded == always_expanded {
                    return;
                }
                self.config.always_expanded = always_expanded;
            }
            TrayConfigInput::ReverseExpandDirectionChanged(reverse) => {
                if self.config.reverse_expand_direction == reverse {
                    return;
                }
                self.config.reverse_expand_direction = reverse;
            }
        }
        let _ = sender.output(TrayConfigOutput::Changed(self.config.clone()));
    }
}
