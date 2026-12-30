//! Config page for the CPU, memory, GPU, and network usage menu widgets.

use crate::bar_settings::network_usage_config::{
    NetworkUsageConfigModel, NetworkUsageConfigOutput,
};
use okshell_config::schema::bars::NetworkUsageConfig;
use okshell_config::schema::menus::NetworkUsageMenuWidgetConfig;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

pub(crate) struct UsageConfigInit {
    /// Widgets without network settings only use the `parts`.
    pub config: NetworkUsageMenuWidgetConfig,
    pub has_network_settings: bool,
}

pub(crate) struct UsageConfigModel {
    config: NetworkUsageMenuWidgetConfig,
    network_settings: Option<Controller<NetworkUsageConfigModel>>,
}

#[derive(Debug)]
pub(crate) enum UsageConfigInput {
    ShowDetails(bool),
    ShowBars(bool),
    ShowGraph(bool),
    GraphHeight(u32),
    NetworkChanged(NetworkUsageConfig),
}

#[derive(Debug)]
pub(crate) enum UsageConfigOutput {
    Changed(NetworkUsageMenuWidgetConfig),
}

#[relm4::component(pub(crate))]
impl Component for UsageConfigModel {
    type CommandOutput = ();
    type Input = UsageConfigInput;
    type Output = UsageConfigOutput;
    type Init = UsageConfigInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 16,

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
                            set_label: &t!("menus-usage-details"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!("menus-usage-details-description"),
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                        },
                    },

                    gtk::Switch {
                        set_valign: gtk::Align::Center,
                        set_active: model.config.parts.show_details,
                        connect_active_notify[sender] => move |s| {
                            sender.input(UsageConfigInput::ShowDetails(s.is_active()));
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
                            set_label: &t!("menus-usage-bars"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!("menus-usage-bars-description"),
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                        },
                    },

                    gtk::Switch {
                        set_valign: gtk::Align::Center,
                        set_active: model.config.parts.show_bars,
                        connect_active_notify[sender] => move |s| {
                            sender.input(UsageConfigInput::ShowBars(s.is_active()));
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
                            set_label: &t!("menus-usage-graph"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!("menus-usage-graph-description"),
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                        },
                    },

                    gtk::Switch {
                        set_valign: gtk::Align::Center,
                        set_active: model.config.parts.show_graph,
                        connect_active_notify[sender] => move |s| {
                            sender.input(UsageConfigInput::ShowGraph(s.is_active()));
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
                            set_label: &t!("menus-usage-graph-height"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_label: &t!("menus-usage-graph-height-description"),
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                        },
                    },

                    gtk::SpinButton {
                        set_valign: gtk::Align::Center,
                        set_range: (30.0, 1000.0),
                        set_increments: (10.0, 50.0),
                        set_value: model.config.parts.graph_height as f64,
                        #[watch]
                        set_sensitive: model.config.parts.show_graph,
                        connect_value_changed[sender] => move |s| {
                            sender.input(UsageConfigInput::GraphHeight(s.value() as u32));
                        },
                    },
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let network_settings = params.has_network_settings.then(|| {
            NetworkUsageConfigModel::builder()
                .launch(params.config.usage.clone())
                .forward(sender.input_sender(), |output| match output {
                    NetworkUsageConfigOutput::Changed(c) => UsageConfigInput::NetworkChanged(c),
                })
        });
        let model = UsageConfigModel {
            config: params.config,
            network_settings,
        };
        let widgets = view_output!();
        if let Some(settings) = &model.network_settings {
            root.append(settings.widget());
        }

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        let old = self.config.clone();
        match message {
            UsageConfigInput::ShowDetails(show) => self.config.parts.show_details = show,
            UsageConfigInput::ShowBars(show) => self.config.parts.show_bars = show,
            UsageConfigInput::ShowGraph(show) => self.config.parts.show_graph = show,
            UsageConfigInput::GraphHeight(height) => self.config.parts.graph_height = height,
            UsageConfigInput::NetworkChanged(usage) => self.config.usage = usage,
        }
        if self.config != old {
            let _ = sender.output(UsageConfigOutput::Changed(self.config.clone()));
        }
    }
}
