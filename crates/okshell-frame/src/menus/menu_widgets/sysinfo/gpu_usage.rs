use std::rc::Rc;

use okshell_config::schema::menus::UsageMenuWidgetConfig;
use okshell_i18n::t;
use okshell_services::sys_info_service;
use okshell_utils::sys_info::{format_used_of_total, spawn_gpu_watcher};
use relm4::factory::{DynamicIndex, FactoryComponent, FactorySender, FactoryVecDeque};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use wayle_sysinfo::types::GpuData;

use super::history_graph::{LineColor, percent_graph, top_margin};
use super::level_anim::{LevelAnim, percent_of};

// ---------------------------------------------------------------------------
// Parent: "GPU" title + list of GPUs
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub(crate) struct GpuUsageModel {
    config: UsageMenuWidgetConfig,
    gpus: FactoryVecDeque<GpuItemModel>,
}

#[derive(Debug)]
pub(crate) enum GpuUsageInput {}

#[derive(Debug)]
pub(crate) enum GpuUsageOutput {}

pub(crate) struct GpuUsageInit {
    pub(crate) config: UsageMenuWidgetConfig,
}

#[derive(Debug)]
pub(crate) enum GpuUsageCommandOutput {
    GpusChanged,
}

#[relm4::component(pub)]
impl Component for GpuUsageModel {
    type CommandOutput = GpuUsageCommandOutput;
    type Input = GpuUsageInput;
    type Output = GpuUsageOutput;
    type Init = GpuUsageInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["gpu-usage-menu-widget"],
            // Hidden if there is no supported GPU.
            #[watch]
            set_visible: !model.gpus.is_empty(),
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,
            set_hexpand: true,
            // The graph only expands within this widget, not the widget within the menu.
            set_vexpand: false,
            set_height_request: model.config.min_height as i32,

            gtk::CenterBox {
                set_hexpand: true,

                #[wrap(Some)]
                set_start_widget = &gtk::Image {
                    add_css_class: "image-surface",
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    set_valign: gtk::Align::Center,
                    set_margin_end: 8,
                    set_icon_name: Some("gpu-symbolic"),
                },

                #[wrap(Some)]
                set_center_widget = &gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: &t!("sysinfo-gpu"),
                },
            },

            #[local_ref]
            gpus_box -> gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 16,
                set_hexpand: true,
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_gpu_watcher(&sender, || GpuUsageCommandOutput::GpusChanged);

        let gpus = FactoryVecDeque::builder()
            .launch(gtk::Box::default())
            .detach();

        let mut model = GpuUsageModel {
            config: params.config,
            gpus,
        };

        // Fill the list right away instead of waiting for the first update.
        model.refresh();

        let gpus_box = model.gpus.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            GpuUsageCommandOutput::GpusChanged => self.refresh(),
        }
    }
}

impl GpuUsageModel {
    fn refresh(&mut self) {
        let gpus = sys_info_service().gpus.get();

        // Same GPUs: update rows in place so the bars animate.
        let same_gpus = self.gpus.len() == gpus.len()
            && self
                .gpus
                .iter()
                .zip(gpus.iter())
                .all(|(item, gpu)| item.id == gpu.id);

        if same_gpus {
            for (index, gpu) in gpus.into_iter().enumerate() {
                self.gpus.send(index, GpuItemInput::Update(gpu));
            }
        } else {
            let mut guard = self.gpus.guard();
            guard.clear();
            for gpu in gpus {
                guard.push_back((gpu, self.config.clone()));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Item: one GPU
// ---------------------------------------------------------------------------

/// The labels are empty for what the GPU doesn't report, which hides them.
#[derive(Debug)]
pub(crate) struct GpuItemModel {
    id: String,
    config: UsageMenuWidgetConfig,
    graph: gtk::DrawingArea,
    /// Whether the GPU reports its usage, so there is something to graph.
    has_usage: bool,
    load_bar: Rc<LevelAnim>,
    memory_bar: Rc<LevelAnim>,
    name_label: String,
    usage_label: String,
    clock_label: String,
    temp_label: String,
    power_label: String,
    memory_label: String,
}

#[derive(Debug)]
pub(crate) enum GpuItemInput {
    Update(GpuData),
}

#[relm4::factory(pub(crate))]
impl FactoryComponent for GpuItemModel {
    type Init = (GpuData, UsageMenuWidgetConfig);
    type Input = GpuItemInput;
    type Output = ();
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "gpu-usage-item",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,
            set_hexpand: true,

            gtk::Label {
                add_css_class: "label-medium-bold",
                set_ellipsize: gtk::pango::EllipsizeMode::End,
                #[watch]
                set_label: self.name_label.as_str(),
                #[watch]
                set_tooltip_text: Some(self.name_label.as_str()),
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_hexpand: true,
                set_homogeneous: true,
                set_visible: self.config.show_details,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,
                    #[watch]
                    set_visible: !self.usage_label.is_empty(),

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-usage"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: self.usage_label.as_str(),
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,
                    #[watch]
                    set_visible: !self.clock_label.is_empty(),

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-gpu-clock"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: self.clock_label.as_str(),
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_hexpand: true,
                set_homogeneous: true,
                set_visible: self.config.show_details,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,
                    #[watch]
                    set_visible: !self.temp_label.is_empty(),

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-temp"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: self.temp_label.as_str(),
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,
                    #[watch]
                    set_visible: !self.power_label.is_empty(),

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-gpu-power"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: self.power_label.as_str(),
                    },
                },
            },

            #[local_ref]
            load_bar -> gtk::LevelBar {
                add_css_class: "gpu-load-bar",
                set_visible: self.config.show_bars,
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_spacing: 4,
                #[watch]
                set_visible: !self.memory_label.is_empty()
                    && (self.config.show_details || self.config.show_bars),

                gtk::Box {
                    set_visible: self.config.show_details,
                    set_orientation: gtk::Orientation::Horizontal,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("sysinfo-gpu-vram"),
                        set_margin_end: 12,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        #[watch]
                        set_label: self.memory_label.as_str(),
                    },
                },

                #[local_ref]
                memory_bar -> gtk::LevelBar {
                    add_css_class: "gpu-memory-bar",
                    set_visible: self.config.show_bars,
                },
            },

            #[local_ref]
            graph -> gtk::DrawingArea {
                set_margin_top: top_margin(self.config.show_bars),
                #[watch]
                set_visible: self.config.show_graph && self.has_usage,
            },
        }
    }

    fn init_model(
        (gpu, config): Self::Init,
        _index: &DynamicIndex,
        _sender: FactorySender<Self>,
    ) -> Self {
        let id = gpu.id.clone();
        let graph = percent_graph(LineColor::Primary, move || {
            sys_info_service()
                .gpu_history
                .filter_map(|gpus| gpus.iter().find(|gpu| gpu.id == id)?.usage_percent)
        });
        let mut model = Self {
            id: gpu.id.clone(),
            config,
            graph,
            has_usage: false,
            load_bar: LevelAnim::new(),
            memory_bar: LevelAnim::new(),
            name_label: String::new(),
            usage_label: String::new(),
            clock_label: String::new(),
            temp_label: String::new(),
            power_label: String::new(),
            memory_label: String::new(),
        };
        model.apply(&gpu);
        model
    }

    fn init_widgets(
        &mut self,
        _index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &gtk::Widget,
        _sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let load_bar = self.load_bar.widget();
        let memory_bar = self.memory_bar.widget();
        let graph = &self.graph;
        let widgets = view_output!();
        widgets
    }

    fn update(&mut self, message: Self::Input, _sender: FactorySender<Self>) {
        match message {
            GpuItemInput::Update(gpu) => self.apply(&gpu),
        }
    }
}

impl GpuItemModel {
    fn apply(&mut self, gpu: &GpuData) {
        fn label<T>(value: Option<T>, format: impl Fn(T) -> String) -> String {
            value.map(format).unwrap_or_default()
        }

        self.has_usage = gpu.asleep || gpu.usage_percent.is_some();
        self.name_label = gpu.name.clone();
        self.usage_label = if gpu.asleep {
            t!("sysinfo-gpu-asleep").to_string()
        } else {
            label(gpu.usage_percent, |usage| format!("{usage:.0}%"))
        };
        self.clock_label = label(gpu.clock_mhz, |clock| format!("{clock} MHz"));
        self.temp_label = label(gpu.temperature_celsius, |temp| format!("{temp:.0}°C"));
        self.power_label = label(gpu.power_watts, |power| format!("{power:.0} W"));

        let memory = gpu.memory_used_bytes.zip(gpu.memory_total_bytes);
        self.memory_label = label(memory, |(used, total)| format_used_of_total(used, total));

        self.load_bar
            .animate_to(gpu.usage_percent.unwrap_or_default() as f64);
        let (used, total) = memory.unwrap_or_default();
        self.memory_bar
            .animate_to(percent_of(used as f64, total as f64));
    }
}
