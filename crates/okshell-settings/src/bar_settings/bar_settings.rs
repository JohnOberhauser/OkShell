use crate::bar_settings::bar_config::{BarConfigInit, BarConfigModel, BarEdge};
use crate::bar_settings::monitor_chip::{MonitorChipModel, MonitorChipOutput};
use crate::settings_navigator::SettingsNavigator;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::bars::{BarsStoreFields, FrameStoreFields};
use okshell_config::schema::config::ConfigStoreFields;
use okshell_i18n::t;
use reactive_graph::prelude::Get;
use relm4::factory::{DynamicIndex, FactoryVecDeque};
use relm4::gtk::prelude::*;
use relm4::gtk::{gdk, gio, glib};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

#[derive(Debug)]
pub(crate) struct BarSettingsModel {
    enable_frame: bool,
    outer_gap: i32,
    inner_gap: i32,
    edge_thickness: i32,
    chips: FactoryVecDeque<MonitorChipModel>,
    available_monitors: Vec<String>,
    selected_monitors: Vec<String>,
    navigator: SettingsNavigator,
    top_bar: Controller<BarConfigModel>,
    bottom_bar: Controller<BarConfigModel>,
    left_bar: Controller<BarConfigModel>,
    right_bar: Controller<BarConfigModel>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum BarSettingsInput {
    EnableFrameToggled(bool),
    EnableFrameChanged(bool),
    OuterGapChanged(i32),
    InnerGapChanged(i32),
    EdgeThicknessChanged(i32),
    OuterGapEffect(i32),
    InnerGapEffect(i32),
    EdgeThicknessEffect(i32),
    AddMonitor(String),
    RemoveMonitor(DynamicIndex),
    AvailableMonitorsChanged(Vec<String>),
    SelectedMonitorsChanged(Vec<String>),
    /// Back to this section's first page (sidebar item clicked).
    ResetNavigation,
}

#[derive(Debug)]
pub(crate) enum BarSettingsOutput {}

pub(crate) struct BarSettingsInit {}

#[derive(Debug)]
pub(crate) enum BarSettingsCommandOutput {}

#[relm4::component(pub)]
impl Component for BarSettingsModel {
    type CommandOutput = BarSettingsCommandOutput;
    type Input = BarSettingsInput;
    type Output = BarSettingsOutput;
    type Init = BarSettingsInit;

    view! {
        #[root]
        gtk::Box {
            set_hexpand: true,
            set_vexpand: true,

            // Built here, then moved into the navigator as its root page in init().
            #[name = "root_page"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 24,

                #[name = "bar_switcher"]
                gtk::StackSwitcher {
                    add_css_class: "settings-switcher",
                    // Full width so it lines up with the groups below.
                    set_halign: gtk::Align::Fill,
                },

                #[name = "bar_stack"]
                gtk::Stack {
                    set_vhomogeneous: false,
                    // No animation: during a crossfade the stack keeps the taller
                    // page's height, then snaps, which makes the scrollbar flicker.
                    set_transition_type: gtk::StackTransitionType::None,

                    // The four bars are added in init().
                    add_child = &gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("bar-frame-section"),
                            set_halign: gtk::Align::Start,
                        },

                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Label {
                                    set_css_classes: &["label-medium", "settings-row-title"],
                                    set_label: &t!("bar-draw-frame"),
                                    set_halign: gtk::Align::Start,
                                    set_valign: gtk::Align::Center,
                                    set_hexpand: true,
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(enable_frame_handler)]
                                    set_active: model.enable_frame,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(BarSettingsInput::EnableFrameToggled(enabled));
                                        glib::Propagation::Proceed
                                    } @enable_frame_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: !model.enable_frame,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("bar-outer-gap"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("bar-outer-gap-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (0.0, 100.0),
                                    set_increments: (1.0, 4.0),
                                    #[watch]
                                    #[block_signal(outer_gap_handler)]
                                    set_value: model.outer_gap as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(BarSettingsInput::OuterGapChanged(s.value() as i32));
                                    } @outer_gap_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: !model.enable_frame,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("bar-inner-gap"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("bar-inner-gap-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (0.0, 100.0),
                                    set_increments: (1.0, 4.0),
                                    #[watch]
                                    #[block_signal(inner_gap_handler)]
                                    set_value: model.inner_gap as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(BarSettingsInput::InnerGapChanged(s.value() as i32));
                                    } @inner_gap_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: model.enable_frame,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("bar-edge-thickness"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("bar-edge-thickness-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (0.0, 100.0),
                                    set_increments: (1.0, 4.0),
                                    #[watch]
                                    #[block_signal(edge_thickness_handler)]
                                    set_value: model.edge_thickness as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(BarSettingsInput::EdgeThicknessChanged(s.value() as i32));
                                    } @edge_thickness_handler,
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
                                        set_label: &t!("bar-monitors"),
                                        set_halign: gtk::Align::Start,
                                    },

                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("bar-monitors-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },

                                    // Empty state
                                    gtk::Label {
                                        #[watch]
                                        set_visible: model.selected_monitors.is_empty(),
                                        set_label: &t!("bar-all-monitors"),
                                        set_halign: gtk::Align::Start,
                                        set_css_classes: &["monitor-chip-empty", "label-small-primary"],
                                    },

                                    // Chips
                                    #[local_ref]
                                    chip_box -> gtk::FlowBox {
                                        set_selection_mode: gtk::SelectionMode::None,
                                        set_row_spacing: 4,
                                        set_column_spacing: 4,
                                        set_homogeneous: false,
                                        #[watch]
                                        set_visible: !model.selected_monitors.is_empty(),
                                    },
                                },

                                #[name = "add_monitor_button"]
                                gtk::MenuButton {
                                    add_css_class: "settings-add-button",
                                    set_label: &t!("bar-add-monitor"),
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    set_sensitive: model.has_unselected_monitors(),
                                },
                            },
                        },
                    } -> {
                        set_name: "frame",
                        set_title: &t!("bar-frame-page-title"),
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let chips = FactoryVecDeque::builder()
            .launch(gtk::FlowBox::default())
            .forward(sender.input_sender(), |output| match output {
                MonitorChipOutput::Remove(index) => BarSettingsInput::RemoveMonitor(index),
            });

        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let enabled = config.bars().frame().enable_frame().get();
            sender_clone.input(BarSettingsInput::EnableFrameChanged(enabled));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let gap = config_manager().config().bars().frame().outer_gap().get();
            sender_clone.input(BarSettingsInput::OuterGapEffect(gap));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let gap = config_manager().config().bars().frame().inner_gap().get();
            sender_clone.input(BarSettingsInput::InnerGapEffect(gap));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let thickness = config_manager()
                .config()
                .bars()
                .frame()
                .edge_thickness()
                .get();
            sender_clone.input(BarSettingsInput::EdgeThicknessEffect(thickness));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let monitors = config.bars().frame().monitor_filter().get();
            sender_clone.input(BarSettingsInput::SelectedMonitorsChanged(monitors));
        });

        if let Some(display) = gdk::Display::default() {
            sender.input(BarSettingsInput::AvailableMonitorsChanged(monitor_names(
                &display,
            )));

            let sender_clone = sender.clone();
            display.connect_notify(Some("monitors"), move |display, _| {
                sender_clone.input(BarSettingsInput::AvailableMonitorsChanged(monitor_names(
                    display,
                )));
            });
        }

        let navigator = SettingsNavigator::new();
        let launch_bar = |edge: BarEdge| {
            BarConfigModel::builder()
                .launch(BarConfigInit {
                    edge,
                    navigator: navigator.clone(),
                })
                .detach()
        };

        let model = BarSettingsModel {
            enable_frame: false,
            outer_gap: 0,
            inner_gap: 0,
            edge_thickness: 0,
            chips,
            available_monitors: Vec::new(),
            selected_monitors: Vec::new(),
            top_bar: launch_bar(BarEdge::Top),
            bottom_bar: launch_bar(BarEdge::Bottom),
            left_bar: launch_bar(BarEdge::Left),
            right_bar: launch_bar(BarEdge::Right),
            navigator,
            _effects: effects,
        };

        let chip_box = model.chips.widget();

        let widgets = view_output!();

        widgets.bar_switcher.set_stack(Some(&widgets.bar_stack));
        // Start each tab at the top instead of keeping the old tab's scroll
        // offset (which gets clamped when the new tab is shorter).
        widgets.bar_stack.connect_visible_child_notify(|stack| {
            if let Some(scrolled) = stack
                .ancestor(gtk::ScrolledWindow::static_type())
                .and_downcast::<gtk::ScrolledWindow>()
            {
                scrolled.vadjustment().set_value(0.0);
            }
        });
        for (name, title, bar) in [
            ("top", t!("bar-tab-top"), &model.top_bar),
            ("left", t!("bar-tab-left"), &model.left_bar),
            ("right", t!("bar-tab-right"), &model.right_bar),
            ("bottom", t!("bar-tab-bottom"), &model.bottom_bar),
        ] {
            widgets
                .bar_stack
                .add_titled(bar.widget(), Some(name), &title);
        }

        // Hand the page over to the navigator, which wraps it in a
        // scrolled, width-clamped page and becomes the root's only child.
        root.remove(&widgets.root_page);
        model
            .navigator
            .push_root(&t!("bar-page-title"), &widgets.root_page);
        root.append(&model.navigator.widget());

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            BarSettingsInput::ResetNavigation => {
                self.navigator.pop_to_root();
            }
            BarSettingsInput::EnableFrameToggled(enabled) => {
                config_manager().update_config(|config| {
                    config.bars.frame.enable_frame = enabled;
                });
            }
            BarSettingsInput::EnableFrameChanged(enable) => {
                self.enable_frame = enable;
            }
            BarSettingsInput::OuterGapChanged(gap) => {
                self.outer_gap = gap;
                config_manager().update_config(|config| {
                    config.bars.frame.outer_gap = gap;
                });
            }
            BarSettingsInput::InnerGapChanged(gap) => {
                self.inner_gap = gap;
                config_manager().update_config(|config| {
                    config.bars.frame.inner_gap = gap;
                });
            }
            BarSettingsInput::EdgeThicknessChanged(thickness) => {
                self.edge_thickness = thickness;
                config_manager().update_config(|config| {
                    config.bars.frame.edge_thickness = thickness;
                });
            }
            BarSettingsInput::OuterGapEffect(gap) => {
                self.outer_gap = gap;
            }
            BarSettingsInput::InnerGapEffect(gap) => {
                self.inner_gap = gap;
            }
            BarSettingsInput::EdgeThicknessEffect(thickness) => {
                self.edge_thickness = thickness;
            }
            BarSettingsInput::AddMonitor(name) => {
                if !self.selected_monitors.contains(&name) {
                    self.selected_monitors.push(name.clone());
                    self.chips.guard().push_back(name);
                    config_manager().update_config(|config| {
                        config.bars.frame.monitor_filter = self.selected_monitors.clone();
                    });
                }
                self.rebuild_menu(widgets, &sender);
            }
            BarSettingsInput::RemoveMonitor(index) => {
                let idx = index.current_index();
                if idx < self.selected_monitors.len() {
                    self.selected_monitors.remove(idx);
                    self.chips.guard().remove(idx);
                    config_manager().update_config(|config| {
                        config.bars.frame.monitor_filter = self.selected_monitors.clone();
                    });
                }
                self.rebuild_menu(widgets, &sender);
            }
            BarSettingsInput::AvailableMonitorsChanged(monitors) => {
                self.available_monitors = monitors;
                self.rebuild_menu(widgets, &sender);
            }
            BarSettingsInput::SelectedMonitorsChanged(monitors) => {
                self.selected_monitors = monitors.clone();
                let mut guard = self.chips.guard();
                guard.clear();
                for name in monitors {
                    guard.push_back(name);
                }
                drop(guard);
                self.rebuild_menu(widgets, &sender);
            }
        }

        self.update_view(widgets, sender);
    }
}

impl BarSettingsModel {
    fn has_unselected_monitors(&self) -> bool {
        self.available_monitors
            .iter()
            .any(|m| !self.selected_monitors.contains(m))
    }

    fn rebuild_menu(&self, widgets: &<Self as Component>::Widgets, sender: &ComponentSender<Self>) {
        let menu = gio::Menu::new();
        let action_group = gio::SimpleActionGroup::new();

        for name in &self.available_monitors {
            if self.selected_monitors.contains(name) {
                continue;
            }

            let action_name = format!("add-{}", name.replace(' ', "-"));
            let action = gio::SimpleAction::new(&action_name, None);

            let sender = sender.input_sender().clone();
            let monitor_name = name.clone();
            action.connect_activate(move |_, _| {
                sender.emit(BarSettingsInput::AddMonitor(monitor_name.clone()));
            });

            action_group.add_action(&action);
            menu.append(Some(name.as_str()), Some(&format!("monitor.{action_name}")));
        }

        widgets
            .add_monitor_button
            .insert_action_group("monitor", Some(&action_group));
        widgets.add_monitor_button.set_menu_model(Some(&menu));
    }
}

fn monitor_names(display: &gdk::Display) -> Vec<String> {
    let monitors = display.monitors();
    (0..monitors.n_items())
        .filter_map(|i| monitors.item(i))
        .filter_map(|obj| obj.downcast::<gdk::Monitor>().ok())
        .filter_map(|m| m.connector().map(|c| c.to_string()))
        .collect()
}
