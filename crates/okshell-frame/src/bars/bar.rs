use crate::bars::bar_widgets::audio_input::{AudioInputInit, AudioInputModel, AudioInputOutput};
use crate::bars::bar_widgets::audio_output::{
    AudioOutputInit, AudioOutputModel, AudioOutputOutput,
};
use crate::bars::bar_widgets::bar_toggle::{BarToggleInit, BarToggleModel};
use crate::bars::bar_widgets::battery::{BatteryInit, BatteryModel, BatteryOutput};
use crate::bars::bar_widgets::bluetooth::{BluetoothInit, BluetoothModel, BluetoothOutput};
use crate::bars::bar_widgets::cava::{CavaInit, CavaModel};
use crate::bars::bar_widgets::clipboard::{ClipboardInit, ClipboardModel, ClipboardOutput};
use crate::bars::bar_widgets::clock::{ClockInit, ClockModel, ClockOutput};
use crate::bars::bar_widgets::cpu::{CpuUsageInit, CpuUsageModel, CpuUsageOutput};
use crate::bars::bar_widgets::disks::{DisksUsageInit, DisksUsageModel, DisksUsageOutput};
use crate::bars::bar_widgets::dock::{DockInit, DockModel, DockOutput};
use crate::bars::bar_widgets::gpu::{GpuUsageInit, GpuUsageModel, GpuUsageOutput};
use crate::bars::bar_widgets::hypr_picker::{HyprPickerInit, HyprPickerModel};
use crate::bars::bar_widgets::idle_inhibitor::{IdleInhibitorInit, IdleInhibitorModel};
use crate::bars::bar_widgets::layout_switcher::{LayoutSwitcherInit, LayoutSwitcherModel};
use crate::bars::bar_widgets::lock::{LockInit, LockModel, LockOutput};
use crate::bars::bar_widgets::logout::{LogoutInit, LogoutModel};
use crate::bars::bar_widgets::media_controls::{MediaControlsInit, MediaControlsModel};
use crate::bars::bar_widgets::media_info::{MediaInfoInit, MediaInfoModel, MediaInfoOutput};
use crate::bars::bar_widgets::memory::{MemoryUsageInit, MemoryUsageModel, MemoryUsageOutput};
use crate::bars::bar_widgets::network::{NetworkInit, NetworkModel, NetworkOutput};
use crate::bars::bar_widgets::network_usage::{
    NetworkUsageInit, NetworkUsageModel, NetworkUsageOutput,
};
use crate::bars::bar_widgets::night_light::{NightLightInit, NightLightModel};
use crate::bars::bar_widgets::notifications::{
    NotificationsInit, NotificationsModel, NotificationsOutput,
};
use crate::bars::bar_widgets::power_profile::{PowerProfileInit, PowerProfileModel};
use crate::bars::bar_widgets::privacy::{PrivacyInit, PrivacyModel};
use crate::bars::bar_widgets::quick_settings::{
    QuickSettingOutput, QuickSettingsInit, QuickSettingsModel,
};
use crate::bars::bar_widgets::reboot::{RebootInit, RebootModel};
use crate::bars::bar_widgets::recording_indicator::{
    RecordingIndicatorInit, RecordingIndicatorModel,
};
use crate::bars::bar_widgets::removable_disks::{RemovableDisksInit, RemovableDisksModel};
use crate::bars::bar_widgets::screenshot::{ScreenshotInit, ScreenshotModel, ScreenshotOutput};
use crate::bars::bar_widgets::shutdown::{ShutdownInit, ShutdownModel};
use crate::bars::bar_widgets::sleep::{SleepInit, SleepModel, SleepOutput};
use crate::bars::bar_widgets::system_tray::{SystemTrayInit, SystemTrayModel};
use crate::bars::bar_widgets::vpn_indicator::{VpnIndicatorInit, VpnIndicatorModel};
use crate::bars::bar_widgets::wallpaper::{WallpaperInit, WallpaperModel, WallpaperOutput};
use crate::bars::bar_widgets::workspaces::{WorkspacesInit, WorkspacesModel};
use crate::menus::menu_widgets::spacer::{SpacerInit, SpacerModel};
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::bars::{
    BarWidget, BarsStoreFields, FrameStoreFields, HorizontalBarStoreFields, VerticalBarStoreFields,
};
use okshell_config::schema::config::ConfigStoreFields;
use okshell_session::sleep::SleepAction;
use okshell_utils::clear_box::clear_box;
use reactive_graph::traits::*;
use relm4::gtk::gdk;
use relm4::gtk::glib;
use relm4::{
    Component, ComponentParts, ComponentSender,
    gtk::{self, Orientation, prelude::*},
};
use std::{fmt::Debug, time::Duration};
use tokio::time::sleep;

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Clone, Copy)]
pub(crate) enum BarType {
    Top,
    Bottom,
    Left,
    Right,
}

pub(crate) struct BarModel {
    monitor: gdk::Monitor,
    h_expand: bool,
    v_expand: bool,
    orientation: Orientation,
    bar_type: BarType,
    start_widgets: Vec<Box<dyn GenericWidgetController>>,
    center_widgets: Vec<Box<dyn GenericWidgetController>>,
    end_widgets: Vec<Box<dyn GenericWidgetController>>,
    min_height: i32,
    min_width: i32,
    css_class: String,
    revealed: bool,
    pointer_hovered: bool,
    drag_hovered: bool,
    hovered: bool,
    hide_token: u64,
    /// The frame isn't drawn, so the bar floats with gaps around it.
    floating: bool,
    gap: i32,
    hover_strip_width: i32,
    hover_strip_height: i32,
    reported_visible: Option<bool>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum BarInput {
    SetStartWidgets(Vec<BarWidget>),
    SetEndWidgets(Vec<BarWidget>),
    SetCenteredWidgets(Vec<BarWidget>),
    SetMinWidth(i32),
    SetMinHeight(i32),
    SetRevealed(bool),
    ToggleRevealed,
    SetPointerHovered(bool),
    SetDragHovered(bool),
    HideTimeout(u64),
    SetFloating(bool),
    SetGap(i32),
}

#[derive(Debug)]
pub(crate) enum BarOutput {
    ClockClicked,
    ClipboardClicked,
    MainMenuClicked,
    NotificationsClicked,
    ScreenshotClicked,
    AppLauncherClicked,
    WallpaperClicked,
    NetworkClicked,
    BluetoothClicked,
    AudioOutputClicked,
    AudioInputClicked,
    BatteryClicked,
    SystemInfoClicked,
    MediaClicked,
    CloseMenu,
    /// The bar started or stopped showing (has content and is revealed).
    VisibilityChanged(bool),
}

pub(crate) struct BarInit {
    pub(crate) bar_type: BarType,
    pub monitor: gdk::Monitor,
}

#[relm4::component(pub)]
impl Component for BarModel {
    type CommandOutput = ();
    type Input = BarInput;
    type Output = BarOutput;
    type Init = BarInit;

    view! {
        #[root]
        gtk::Box {
            // A 1px strip along the screen edge, so a hidden bar can be revealed by hovering.
            // An empty bar has nothing to reveal, so it gets no strip and takes no space.
            #[watch]
            set_width_request: if model.is_empty() { -1 } else { model.hover_strip_width },
            #[watch]
            set_height_request: if model.is_empty() { -1 } else { model.hover_strip_height },
            add_controller = gtk::EventControllerMotion {
                connect_enter[sender] => move |_, _, _| {
                    sender.input(BarInput::SetPointerHovered(true));
                },
                connect_leave[sender] => move |_| {
                    sender.input(BarInput::SetPointerHovered(false));
                },
            },
            add_controller = gtk::DropControllerMotion {
                connect_enter[sender] => move |_, _, _| {
                    sender.input(BarInput::SetDragHovered(true));
                },
                connect_leave[sender] => move |_| {
                    sender.input(BarInput::SetDragHovered(false));
                },
            },

            gtk::Revealer {
                #[watch]
                set_reveal_child: model.revealed || model.hovered,
                set_transition_type: transition_type,

                gtk::CenterBox {
                    set_css_classes: &["bar", model.css_class.as_str()],
                    #[watch]
                    set_visible: !model.is_empty(),
                    #[watch]
                    set_margin_top: model.margins().top,
                    #[watch]
                    set_margin_bottom: model.margins().bottom,
                    #[watch]
                    set_margin_start: model.margins().start,
                    #[watch]
                    set_margin_end: model.margins().end,
                    #[watch]
                    set_hexpand: model.h_expand,
                    set_vexpand: model.v_expand,
                    set_orientation: model.orientation,
                    #[watch]
                    set_width_request: model.min_width,
                    #[watch]
                    set_height_request: model.min_height,

                    #[wrap(Some)]
                    #[name = "start_container"]
                    set_start_widget = &gtk::Box {
                        set_css_classes: &["bar-widget-container", "start-container"],
                        set_orientation: model.orientation,
                    },

                    #[wrap(Some)]
                    #[name = "center_container"]
                    set_center_widget = &gtk::Box {
                        set_css_classes: &["bar-widget-container", "center-container"],
                        set_orientation: model.orientation,
                    },

                    #[wrap(Some)]
                    #[name = "end_container"]
                    set_end_widget = &gtk::Box {
                        set_css_classes: &["bar-widget-container", "end-container"],
                        set_orientation: model.orientation,
                    },
                },
            },
        },
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let base_config = config_manager().config();

        let orientation: Orientation;

        let h_expand: bool;
        let v_expand: bool;
        let css_class: String;
        let transition_type: gtk::RevealerTransitionType;
        let hover_strip_width: i32;
        let hover_strip_height: i32;
        let reveal_by_default: bool;
        let mut effects = EffectScope::new();

        match params.bar_type {
            BarType::Top => {
                orientation = Orientation::Horizontal;
                h_expand = true;
                v_expand = false;
                css_class = "bar-top".to_string();
                transition_type = gtk::RevealerTransitionType::SlideDown;
                hover_strip_width = -1;
                hover_strip_height = 1;
                reveal_by_default = config_manager()
                    .config()
                    .bars()
                    .top_bar()
                    .reveal_by_default()
                    .get_untracked();

                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let min = config_manager()
                        .config()
                        .bars()
                        .top_bar()
                        .minimum_height()
                        .get();
                    sender_clone.input(BarInput::SetMinHeight(min));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().top_bar().left_widgets().get();
                    sender_clone.input(BarInput::SetStartWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().top_bar().right_widgets().get();
                    sender_clone.input(BarInput::SetEndWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().top_bar().center_widgets().get();
                    sender_clone.input(BarInput::SetCenteredWidgets(widgets));
                });
            }
            BarType::Bottom => {
                orientation = Orientation::Horizontal;
                h_expand = true;
                v_expand = false;
                css_class = "bar-bottom".to_string();
                transition_type = gtk::RevealerTransitionType::SlideUp;
                hover_strip_width = -1;
                hover_strip_height = 1;
                reveal_by_default = config_manager()
                    .config()
                    .bars()
                    .bottom_bar()
                    .reveal_by_default()
                    .get_untracked();

                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let min = config_manager()
                        .config()
                        .bars()
                        .bottom_bar()
                        .minimum_height()
                        .get();
                    sender_clone.input(BarInput::SetMinHeight(min));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().bottom_bar().left_widgets().get();
                    sender_clone.input(BarInput::SetStartWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().bottom_bar().right_widgets().get();
                    sender_clone.input(BarInput::SetEndWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().bottom_bar().center_widgets().get();
                    sender_clone.input(BarInput::SetCenteredWidgets(widgets));
                });
            }
            BarType::Left => {
                orientation = Orientation::Vertical;
                v_expand = true;
                h_expand = false;
                css_class = "bar-left".to_string();
                transition_type = gtk::RevealerTransitionType::SlideRight;
                hover_strip_width = 1;
                hover_strip_height = -1;
                reveal_by_default = config_manager()
                    .config()
                    .bars()
                    .left_bar()
                    .reveal_by_default()
                    .get_untracked();

                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let min = config_manager()
                        .config()
                        .bars()
                        .left_bar()
                        .minimum_width()
                        .get();
                    sender_clone.input(BarInput::SetMinWidth(min));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().left_bar().top_widgets().get();
                    sender_clone.input(BarInput::SetStartWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().left_bar().bottom_widgets().get();
                    sender_clone.input(BarInput::SetEndWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().left_bar().center_widgets().get();
                    sender_clone.input(BarInput::SetCenteredWidgets(widgets));
                });
            }
            BarType::Right => {
                orientation = Orientation::Vertical;
                v_expand = true;
                h_expand = false;
                css_class = "bar-right".to_string();
                transition_type = gtk::RevealerTransitionType::SlideLeft;
                hover_strip_width = 1;
                hover_strip_height = -1;
                reveal_by_default = config_manager()
                    .config()
                    .bars()
                    .right_bar()
                    .reveal_by_default()
                    .get_untracked();

                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let min = config_manager()
                        .config()
                        .bars()
                        .right_bar()
                        .minimum_width()
                        .get();
                    sender_clone.input(BarInput::SetMinWidth(min));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().right_bar().top_widgets().get();
                    sender_clone.input(BarInput::SetStartWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().right_bar().bottom_widgets().get();
                    sender_clone.input(BarInput::SetEndWidgets(widgets));
                });

                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.bars().right_bar().center_widgets().get();
                    sender_clone.input(BarInput::SetCenteredWidgets(widgets));
                });
            }
        }

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let draw_frame = config_manager()
                .config()
                .bars()
                .frame()
                .enable_frame()
                .get();
            sender_clone.input(BarInput::SetFloating(!draw_frame));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let gap = config_manager().config().bars().frame().outer_gap().get();
            sender_clone.input(BarInput::SetGap(gap));
        });

        let model = BarModel {
            monitor: params.monitor,
            h_expand,
            v_expand,
            orientation,
            bar_type: params.bar_type,
            start_widgets: Vec::new(),
            center_widgets: Vec::new(),
            end_widgets: Vec::new(),
            min_width: 0,
            min_height: 0,
            css_class,
            revealed: false,
            pointer_hovered: false,
            drag_hovered: false,
            hovered: false,
            hide_token: 0,
            floating: false,
            gap: 0,
            hover_strip_width,
            hover_strip_height,
            reported_visible: None,
            _effects: effects,
        };

        let widgets = view_output!();

        if reveal_by_default {
            let sender_clone = sender.clone();
            sender.oneshot_command(async move {
                sleep(Duration::from_secs(1)).await;
                sender_clone.input(BarInput::SetRevealed(true));
            });
        }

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
            BarInput::SetStartWidgets(bar_widgets) => {
                clear_box(&widgets.start_container);
                self.start_widgets.clear();
                for item in bar_widgets {
                    let controller = BarModel::build_widget(
                        self.orientation,
                        self.bar_type,
                        self.monitor.clone(),
                        &item,
                        &sender,
                    );
                    widgets.start_container.append(&controller.root_widget());
                    self.start_widgets.push(controller);
                }
            }
            BarInput::SetEndWidgets(bar_widgets) => {
                clear_box(&widgets.end_container);
                self.end_widgets.clear();
                for item in bar_widgets {
                    let controller = BarModel::build_widget(
                        self.orientation,
                        self.bar_type,
                        self.monitor.clone(),
                        &item,
                        &sender,
                    );
                    widgets.end_container.append(&controller.root_widget());
                    self.end_widgets.push(controller);
                }
            }
            BarInput::SetCenteredWidgets(bar_widgets) => {
                clear_box(&widgets.center_container);
                self.center_widgets.clear();
                for item in bar_widgets {
                    let controller = BarModel::build_widget(
                        self.orientation,
                        self.bar_type,
                        self.monitor.clone(),
                        &item,
                        &sender,
                    );
                    widgets.center_container.append(&controller.root_widget());
                    self.center_widgets.push(controller);
                }
            }
            BarInput::SetMinWidth(min) => {
                self.min_width = min;
            }
            BarInput::SetMinHeight(min) => {
                self.min_height = min;
            }
            BarInput::SetRevealed(revealed) => {
                self.revealed = revealed;
            }
            BarInput::ToggleRevealed => {
                self.revealed = !self.revealed;
            }
            BarInput::SetPointerHovered(h) => {
                self.pointer_hovered = h;
                self.on_hover_changed(&sender);
            }
            BarInput::SetDragHovered(h) => {
                self.drag_hovered = h;
                self.on_hover_changed(&sender);
            }
            BarInput::HideTimeout(generation) => {
                if generation == self.hide_token && !self.pointer_hovered && !self.drag_hovered {
                    self.hovered = false;
                }
            }
            BarInput::SetFloating(floating) => {
                self.floating = floating;
            }
            BarInput::SetGap(gap) => {
                self.gap = gap.max(0);
            }
        }

        // Hover-reveals don't count, so menus don't shift while the pointer passes over a bar.
        let visible = !self.is_empty() && self.revealed;
        if self.reported_visible != Some(visible) {
            self.reported_visible = Some(visible);
            let _ = sender.output(BarOutput::VisibilityChanged(visible));
        }

        self.update_view(widgets, sender);
    }
}

struct Margins {
    top: i32,
    bottom: i32,
    start: i32,
    end: i32,
}

impl BarModel {
    fn is_empty(&self) -> bool {
        self.start_widgets.is_empty()
            && self.center_widgets.is_empty()
            && self.end_widgets.is_empty()
            && self.min_width == 0
            && self.min_height == 0
    }

    /// Gaps on the outer side and the two ends of the bar, none on the side facing the windows.
    /// The side bars' top/bottom gaps double as the gap to the top/bottom bars, and the bar
    /// container then measures exactly outer gap + bar, which is what the frame spacer needs.
    fn margins(&self) -> Margins {
        let gap = if self.floating { self.gap } else { 0 };
        match self.bar_type {
            BarType::Top => Margins {
                top: gap,
                bottom: 0,
                start: gap,
                end: gap,
            },
            BarType::Bottom => Margins {
                top: 0,
                bottom: gap,
                start: gap,
                end: gap,
            },
            BarType::Left => Margins {
                top: gap,
                bottom: gap,
                start: gap,
                end: 0,
            },
            BarType::Right => Margins {
                top: gap,
                bottom: gap,
                start: 0,
                end: gap,
            },
        }
    }

    fn on_hover_changed(&mut self, sender: &ComponentSender<Self>) {
        // Any change invalidates a pending hide.
        self.hide_token = self.hide_token.wrapping_add(1);

        if self.pointer_hovered || self.drag_hovered {
            self.hovered = true;
        } else {
            let generation = self.hide_token;
            let tx = sender.input_sender().clone();
            glib::timeout_add_local_once(Duration::from_millis(150), move || {
                let _ = tx.send(BarInput::HideTimeout(generation));
            });
        }
    }

    fn build_widget(
        orientation: Orientation,
        bar_type: BarType,
        monitor: gdk::Monitor,
        widget: &BarWidget,
        sender: &ComponentSender<Self>,
    ) -> Box<dyn GenericWidgetController> {
        match widget {
            BarWidget::AudioInput(clicks) => Box::new(
                AudioInputModel::builder()
                    .launch(AudioInputInit {
                        orientation,
                        clicks: clicks.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        AudioInputOutput::Clicked => BarOutput::AudioInputClicked,
                    }),
            ),
            BarWidget::AudioOutput(clicks) => Box::new(
                AudioOutputModel::builder()
                    .launch(AudioOutputInit {
                        orientation,
                        clicks: clicks.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        AudioOutputOutput::Clicked => BarOutput::AudioOutputClicked,
                    }),
            ),
            BarWidget::BarToggle(config) => Box::new(
                BarToggleModel::builder()
                    .launch(BarToggleInit {
                        orientation,
                        config: config.clone(),
                    })
                    .detach(),
            ),
            BarWidget::Battery => Box::new(BatteryModel::builder().launch(BatteryInit {}).forward(
                sender.output_sender(),
                |msg| match msg {
                    BatteryOutput::Clicked => BarOutput::BatteryClicked,
                },
            )),
            BarWidget::Bluetooth(clicks) => Box::new(
                BluetoothModel::builder()
                    .launch(BluetoothInit {
                        clicks: clicks.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        BluetoothOutput::Clicked => BarOutput::BluetoothClicked,
                    }),
            ),
            BarWidget::AudioVisualizer(config) => Box::new(
                CavaModel::builder()
                    .launch(CavaInit {
                        orientation,
                        config: config.clone(),
                    })
                    .detach(),
            ),
            BarWidget::Clipboard => Box::new(
                ClipboardModel::builder()
                    .launch(ClipboardInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        ClipboardOutput::Clicked => BarOutput::ClipboardClicked,
                    }),
            ),
            BarWidget::Clock => Box::new(
                ClockModel::builder()
                    .launch(ClockInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        ClockOutput::Clicked => BarOutput::ClockClicked,
                    }),
            ),
            BarWidget::CpuUsage(clicks) => Box::new(
                CpuUsageModel::builder()
                    .launch(CpuUsageInit {
                        clicks: clicks.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        CpuUsageOutput::Clicked => BarOutput::SystemInfoClicked,
                    }),
            ),
            BarWidget::DiskUsage(clicks) => Box::new(
                DisksUsageModel::builder()
                    .launch(DisksUsageInit {
                        clicks: clicks.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        DisksUsageOutput::Clicked => BarOutput::SystemInfoClicked,
                    }),
            ),
            BarWidget::GpuUsage(clicks) => Box::new(
                GpuUsageModel::builder()
                    .launch(GpuUsageInit {
                        clicks: clicks.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        GpuUsageOutput::Clicked => BarOutput::SystemInfoClicked,
                    }),
            ),
            BarWidget::Hibernate => Box::new(
                SleepModel::builder()
                    .launch(SleepInit {
                        action: SleepAction::Hibernate,
                        orientation,
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        SleepOutput::CloseMenu => BarOutput::CloseMenu,
                    }),
            ),
            BarWidget::Dock => Box::new(
                DockModel::builder()
                    .launch(DockInit {
                        orientation,
                        bar_type,
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        DockOutput::AppLauncherClicked => BarOutput::AppLauncherClicked,
                    }),
            ),
            BarWidget::LayoutSwitcher => Box::new(
                LayoutSwitcherModel::builder()
                    .launch(LayoutSwitcherInit {
                        orientation,
                        monitor,
                    })
                    .detach(),
            ),
            BarWidget::Workspaces(config) => Box::new(
                WorkspacesModel::builder()
                    .launch(WorkspacesInit {
                        orientation,
                        config: config.clone(),
                    })
                    .detach(),
            ),
            BarWidget::HyprPicker => Box::new(
                HyprPickerModel::builder()
                    .launch(HyprPickerInit { orientation })
                    .detach(),
            ),
            BarWidget::Lock => Box::new(
                LockModel::builder()
                    .launch(LockInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        LockOutput::CloseMenu => BarOutput::CloseMenu,
                    }),
            ),
            BarWidget::Logout => Box::new(
                LogoutModel::builder()
                    .launch(LogoutInit { orientation })
                    .detach(),
            ),
            BarWidget::MemoryUsage(clicks) => Box::new(
                MemoryUsageModel::builder()
                    .launch(MemoryUsageInit {
                        clicks: clicks.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        MemoryUsageOutput::Clicked => BarOutput::SystemInfoClicked,
                    }),
            ),
            BarWidget::QuickSettings(config) => Box::new(
                QuickSettingsModel::builder()
                    .launch(QuickSettingsInit {
                        orientation,
                        config: config.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        QuickSettingOutput::Clicked => BarOutput::MainMenuClicked,
                    }),
            ),
            BarWidget::Network(clicks) => Box::new(
                NetworkModel::builder()
                    .launch(NetworkInit {
                        clicks: clicks.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        NetworkOutput::Clicked => BarOutput::NetworkClicked,
                    }),
            ),
            BarWidget::NetworkUsage(config) => Box::new(
                NetworkUsageModel::builder()
                    .launch(NetworkUsageInit {
                        config: config.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        NetworkUsageOutput::Clicked => BarOutput::SystemInfoClicked,
                    }),
            ),
            BarWidget::IdleInhibitor => Box::new(
                IdleInhibitorModel::builder()
                    .launch(IdleInhibitorInit { orientation })
                    .detach(),
            ),
            BarWidget::NightLight => Box::new(
                NightLightModel::builder()
                    .launch(NightLightInit { orientation })
                    .detach(),
            ),
            BarWidget::Notifications(config) => Box::new(
                NotificationsModel::builder()
                    .launch(NotificationsInit {
                        orientation,
                        config: config.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        NotificationsOutput::Clicked => BarOutput::NotificationsClicked,
                    }),
            ),
            BarWidget::PowerProfile => Box::new(
                PowerProfileModel::builder()
                    .launch(PowerProfileInit {})
                    .detach(),
            ),
            BarWidget::Privacy(config) => Box::new(
                PrivacyModel::builder()
                    .launch(PrivacyInit {
                        orientation,
                        config: config.clone(),
                    })
                    .detach(),
            ),
            BarWidget::Reboot => Box::new(
                RebootModel::builder()
                    .launch(RebootInit { orientation })
                    .detach(),
            ),
            BarWidget::RecordingIndicator => Box::new(
                RecordingIndicatorModel::builder()
                    .launch(RecordingIndicatorInit { orientation })
                    .detach(),
            ),
            BarWidget::RemovableDisks => Box::new(
                RemovableDisksModel::builder()
                    .launch(RemovableDisksInit { orientation })
                    .detach(),
            ),
            BarWidget::Screenshot => Box::new(
                ScreenshotModel::builder()
                    .launch(ScreenshotInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        ScreenshotOutput::Clicked => BarOutput::ScreenshotClicked,
                    }),
            ),
            BarWidget::Shutdown => Box::new(
                ShutdownModel::builder()
                    .launch(ShutdownInit { orientation })
                    .detach(),
            ),
            BarWidget::Spacer(config) => Box::new(
                SpacerModel::builder()
                    .launch(SpacerInit {
                        config: config.clone(),
                        orientation,
                    })
                    .detach(),
            ),
            BarWidget::MediaControls(config) => Box::new(
                MediaControlsModel::builder()
                    .launch(MediaControlsInit {
                        orientation,
                        config: config.clone(),
                    })
                    .detach(),
            ),
            BarWidget::MediaInfo(config) => Box::new(
                MediaInfoModel::builder()
                    .launch(MediaInfoInit {
                        orientation,
                        config: config.clone(),
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        MediaInfoOutput::Clicked => BarOutput::MediaClicked,
                    }),
            ),
            BarWidget::Suspend => Box::new(
                SleepModel::builder()
                    .launch(SleepInit {
                        action: SleepAction::Suspend,
                        orientation,
                    })
                    .forward(sender.output_sender(), |msg| match msg {
                        SleepOutput::CloseMenu => BarOutput::CloseMenu,
                    }),
            ),
            BarWidget::Tray(config) => Box::new(
                SystemTrayModel::builder()
                    .launch(SystemTrayInit {
                        orientation,
                        config: config.clone(),
                    })
                    .detach(),
            ),
            BarWidget::VpnIndicator => Box::new(
                VpnIndicatorModel::builder()
                    .launch(VpnIndicatorInit {})
                    .detach(),
            ),
            BarWidget::Wallpaper => Box::new(
                WallpaperModel::builder()
                    .launch(WallpaperInit { orientation })
                    .forward(sender.output_sender(), |msg| match msg {
                        WallpaperOutput::Clicked => BarOutput::WallpaperClicked,
                    }),
            ),
        }
    }
}

impl Debug for BarModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BarModel")
            .field("expanded", &self.h_expand)
            .field("orientation", &self.orientation)
            .finish()
    }
}
