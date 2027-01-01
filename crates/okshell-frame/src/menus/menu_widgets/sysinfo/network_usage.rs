use std::rc::Rc;

use okshell_config::schema::menus::{NetworkUsageMenuWidgetConfig, UsageMenuWidgetConfig};
use okshell_i18n::t;
use okshell_utils::network_usage::{NetworkUsage, format_bytes, format_rate, rate_percent};
use okshell_utils::sys_info::spawn_network_usage_watcher;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

use super::history_graph::{network_graph, top_margin};
use super::level_anim::LevelAnim;

#[derive(Debug, Clone)]
pub(crate) struct NetworkUsageModel {
    parts: UsageMenuWidgetConfig,
    /// Mbit/s at which a bar is full.
    max_speed_mbps: u32,
    download_bar: Rc<LevelAnim>,
    upload_bar: Rc<LevelAnim>,
    download_label: String,
    upload_label: String,
    downloaded_label: String,
    uploaded_label: String,
}

#[derive(Debug)]
pub(crate) enum NetworkUsageInput {}

#[derive(Debug)]
pub(crate) enum NetworkUsageOutput {}

pub(crate) struct NetworkUsageInit {
    pub(crate) config: NetworkUsageMenuWidgetConfig,
}

#[derive(Debug)]
pub(crate) enum NetworkUsageCommandOutput {
    UsageChanged,
}

#[relm4::component(pub)]
impl Component for NetworkUsageModel {
    type CommandOutput = NetworkUsageCommandOutput;
    type Input = NetworkUsageInput;
    type Output = NetworkUsageOutput;
    type Init = NetworkUsageInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["network-usage-menu-widget"],
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,
            set_hexpand: true,
            // The graph only expands within this widget, not the widget within the menu.
            set_vexpand: false,
            set_height_request: model.parts.min_height as i32,

            gtk::CenterBox {
                set_hexpand: true,

                #[wrap(Some)]
                set_start_widget = &gtk::Image {
                    add_css_class: "image-surface",
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    set_valign: gtk::Align::Center,
                    set_margin_end: 8,
                    set_icon_name: Some("network-transmit-receive-symbolic"),
                },

                #[wrap(Some)]
                set_center_widget = &gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: &t!("sysinfo-network"),
                },
            },

            gtk::Box {
                set_visible: model.parts.show_details || model.parts.show_bars,
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_spacing: 4,

                gtk::Box {
                    set_visible: model.parts.show_details,
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-download"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: model.download_label.as_str(),
                    },

                    // Takes the leftover space and pushes "Total" to the far right.
                    gtk::Box {
                        set_hexpand: true,
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-total"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: model.downloaded_label.as_str(),
                    },
                },

                #[local_ref]
                download_bar -> gtk::LevelBar {
                    add_css_class: "network-download-bar",
                    set_visible: model.parts.show_bars,
                },
            },

            gtk::Box {
                set_visible: model.parts.show_details || model.parts.show_bars,
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_spacing: 4,

                gtk::Box {
                    set_visible: model.parts.show_details,
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-upload"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: model.upload_label.as_str(),
                    },

                    gtk::Box {
                        set_hexpand: true,
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-total"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: model.uploaded_label.as_str(),
                    },
                },

                #[local_ref]
                upload_bar -> gtk::LevelBar {
                    add_css_class: "network-upload-bar",
                    set_visible: model.parts.show_bars,
                },
            },

            #[local_ref]
            graph -> gtk::Box {
                set_margin_top: top_margin(model.parts.show_bars),
                set_visible: model.parts.show_graph,
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_network_usage_watcher(&sender, || NetworkUsageCommandOutput::UsageChanged);

        let mut model = NetworkUsageModel {
            max_speed_mbps: params.config.usage.max_speed_mbps,
            parts: params.config.parts,
            download_bar: LevelAnim::new(),
            upload_bar: LevelAnim::new(),
            download_label: String::new(),
            upload_label: String::new(),
            downloaded_label: String::new(),
            uploaded_label: String::new(),
        };

        // Fill labels and bars right away instead of waiting for the first update.
        model.refresh();

        let download_bar = model.download_bar.widget();
        let upload_bar = model.upload_bar.widget();
        let graph = &network_graph();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NetworkUsageCommandOutput::UsageChanged => self.refresh(),
        }
        self.update_view(widgets, sender);
    }
}

impl NetworkUsageModel {
    fn refresh(&mut self) {
        let usage = NetworkUsage::current();

        self.download_label = format_rate(usage.download_rate);
        self.upload_label = format_rate(usage.upload_rate);
        self.downloaded_label = format_bytes(usage.downloaded);
        self.uploaded_label = format_bytes(usage.uploaded);

        self.download_bar
            .animate_to(rate_percent(usage.download_rate, self.max_speed_mbps));
        self.upload_bar
            .animate_to(rate_percent(usage.upload_rate, self.max_speed_mbps));
    }
}
