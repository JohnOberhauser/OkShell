//! Config page for the menu widgets that are a scrolling list (notifications, clipboard, ...).

use okshell_config::schema::menus::ListHeight;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

pub(crate) struct ListHeightConfigModel {
    height: ListHeight,
}

#[derive(Debug)]
pub(crate) enum ListHeightConfigInput {
    ExpandVertically(bool),
    MinHeight(u32),
}

#[derive(Debug)]
pub(crate) enum ListHeightConfigOutput {
    Changed(ListHeight),
}

#[relm4::component(pub(crate))]
impl Component for ListHeightConfigModel {
    type CommandOutput = ();
    type Input = ListHeightConfigInput;
    type Output = ListHeightConfigOutput;
    type Init = ListHeight;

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
                        set_label: &t!("menus-list-expand"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("menus-list-expand-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_active: model.height.expand_vertically,
                    connect_active_notify[sender] => move |s| {
                        sender.input(ListHeightConfigInput::ExpandVertically(s.is_active()));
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
                        set_label: &t!("menus-list-min-height"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("menus-list-min-height-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::SpinButton {
                    set_valign: gtk::Align::Center,
                    set_range: (50.0, 2000.0),
                    set_increments: (10.0, 50.0),
                    set_value: model.height.min_height as f64,
                    #[watch]
                    set_sensitive: !model.height.expand_vertically,
                    connect_value_changed[sender] => move |s| {
                        sender.input(ListHeightConfigInput::MinHeight(s.value() as u32));
                    },
                },
            },
        }
    }

    fn init(
        height: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = ListHeightConfigModel { height };
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ListHeightConfigInput::ExpandVertically(expand) => {
                self.height.expand_vertically = expand;
            }
            ListHeightConfigInput::MinHeight(min_height) => self.height.min_height = min_height,
        }
        let _ = sender.output(ListHeightConfigOutput::Changed(self.height));
    }
}
