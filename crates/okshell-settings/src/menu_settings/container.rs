//! Settings for a container widget: its layout, plus its own widget list.

use crate::menu_settings::menu_widget_list::{
    MenuWidgetListInit, MenuWidgetListModel, MenuWidgetListOutput,
};
use crate::settings_navigator::SettingsNavigator;
use okshell_config::schema::common::Orientation;
use okshell_config::schema::menus::{ContainerConfig, MenuWidget};
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

#[derive(Debug)]
pub struct ContainerConfigModel {
    config: ContainerConfig,
    widget_list: Controller<MenuWidgetListModel>,
}

#[derive(Debug)]
pub enum ContainerConfigInput {
    SpacingChanged(i32),
    MinWidthChanged(i32),
    OrientationChanged(Orientation),
    WidgetsChanged(Vec<MenuWidget>),
}

#[derive(Debug)]
pub enum ContainerConfigOutput {
    Changed(ContainerConfig),
}

pub struct ContainerConfigInit {
    pub config: ContainerConfig,
    pub navigator: SettingsNavigator,
    /// Where this container lives, e.g. "Quick Settings menu · Container".
    pub context: String,
}

#[relm4::component(pub)]
impl Component for ContainerConfigModel {
    type CommandOutput = ();
    type Input = ContainerConfigInput;
    type Output = ContainerConfigOutput;
    type Init = ContainerConfigInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 24,

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-large-bold", "settings-section-title"],
                    set_label: &t!("menus-container-layout-section"),
                    set_halign: gtk::Align::Start,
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
                                set_label: &t!("menus-container-orientation"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-container-orientation-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&gtk::StringList::new(&[
                                &t!("menus-container-horizontal"),
                                &t!("menus-container-vertical"),
                            ])),
                            set_selected: match model.config.orientation {
                                Orientation::Horizontal => 0,
                                Orientation::Vertical => 1,
                            },
                            connect_selected_notify[sender] => move |dd| {
                                let orientation = match dd.selected() {
                                    0 => Orientation::Horizontal,
                                    _ => Orientation::Vertical,
                                };
                                sender.input(ContainerConfigInput::OrientationChanged(orientation));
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
                                set_label: &t!("menus-container-spacing"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-container-spacing-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 100.0),
                            set_increments: (1.0, 10.0),
                            set_value: model.config.spacing as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ContainerConfigInput::SpacingChanged(s.value() as i32));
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
                                set_label: &t!("menus-container-minimum-width"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("common-in-pixels"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 2000.0),
                            set_increments: (1.0, 10.0),
                            set_value: model.config.minimum_width as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(ContainerConfigInput::MinWidthChanged(s.value() as i32));
                            },
                        },
                    },
                },
            },

            model.widget_list.widget().clone() {},
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let widget_list = MenuWidgetListModel::builder()
            .launch(MenuWidgetListInit {
                title: t!("menus-widgets-section"),
                context: init.context,
                widgets: init.config.widgets.clone(),
                navigator: init.navigator,
            })
            .forward(sender.input_sender(), |output| match output {
                MenuWidgetListOutput::Changed(widgets) => {
                    ContainerConfigInput::WidgetsChanged(widgets)
                }
            });

        let model = ContainerConfigModel {
            config: init.config,
            widget_list,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ContainerConfigInput::SpacingChanged(spacing) => self.config.spacing = spacing,
            ContainerConfigInput::MinWidthChanged(width) => self.config.minimum_width = width,
            ContainerConfigInput::OrientationChanged(o) => self.config.orientation = o,
            ContainerConfigInput::WidgetsChanged(widgets) => self.config.widgets = widgets,
        }
        let _ = sender.output(ContainerConfigOutput::Changed(self.config.clone()));
    }
}
