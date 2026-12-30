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
use okshell_common::box_with_resize::BoxWithResize;
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::bars::{
    BarStyle, BarWidget, BarsStoreFields, FrameStoreFields, HorizontalBarStoreFields,
    VerticalBarStoreFields,
};
use okshell_config::schema::config::ConfigStoreFields;
use okshell_session::sleep::SleepAction;
use okshell_utils::clear_box::clear_box;
use reactive_graph::traits::*;
use relm4::gtk::gdk;
use relm4::gtk::glib;
use relm4::{
    Component, ComponentParts, ComponentSender, RelmWidgetExt,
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
    style: BarStyle,
    gap: i32,
    hover_strip_width: i32,
    hover_strip_height: i32,
    reported_visible: Option<bool>,
    /// Whether the bar is split, and whether its gaps are open.
    reported_sections: (bool, bool),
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
    SetStyle(BarStyle),
    /// One of the bar's widgets was shown or hidden.
    WidgetVisibilityChanged,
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
    SectionsChanged {
        /// The bar is split up into its sections.
        split: bool,
        /// The space between the sections should let input through to whatever is
        /// behind it.
        open_gaps: bool,
    },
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
                    set_class_active: ("bar-sections", model.is_split()),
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
                    set_start_widget = &BoxWithResize::with_orientation(model.orientation) -> BoxWithResize {
                        set_css_classes: &["bar-widget-container", "start-container"],
                    },

                    #[wrap(Some)]
                    #[name = "center_container"]
                    set_center_widget = &BoxWithResize::with_orientation(model.orientation) -> BoxWithResize {
                        set_css_classes: &["bar-widget-container", "center-container"],
                    },

                    #[wrap(Some)]
                    #[name = "end_container"]
                    set_end_widget = &BoxWithResize::with_orientation(model.orientation) -> BoxWithResize {
                        set_css_classes: &["bar-widget-container", "end-container"],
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

        let sender_clone = sender.clone();
        let bar_type = params.bar_type;
        effects.push(move |_| {
            sender_clone.input(BarInput::SetStyle(bar_style(bar_type)));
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
            style: BarStyle::default(),
            gap: 0,
            hover_strip_width,
            hover_strip_height,
            reported_visible: None,
            reported_sections: (false, false),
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
                clear_box(widgets.start_container.upcast_ref());
                self.start_widgets.clear();
                self.start_widgets =
                    self.fill_section(&widgets.start_container, bar_widgets, &sender);
            }
            BarInput::SetEndWidgets(bar_widgets) => {
                clear_box(widgets.end_container.upcast_ref());
                self.end_widgets.clear();
                self.end_widgets = self.fill_section(&widgets.end_container, bar_widgets, &sender);
            }
            BarInput::SetCenteredWidgets(bar_widgets) => {
                clear_box(widgets.center_container.upcast_ref());
                self.center_widgets.clear();
                self.center_widgets =
                    self.fill_section(&widgets.center_container, bar_widgets, &sender);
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
            BarInput::SetStyle(style) => {
                self.style = style;
            }
            // Handled by update_sections below.
            BarInput::WidgetVisibilityChanged => {}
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

        // A bar that is only shown while hovered keeps its gaps closed. Otherwise the pointer
        // would leave the bar on its way to a section, and the bar would hide.
        let split = self.is_split();
        let open_gaps = split && self.revealed;
        if self.reported_sections != (split, open_gaps) {
            self.reported_sections = (split, open_gaps);
            let _ = sender.output(BarOutput::SectionsChanged { split, open_gaps });
        }

        self.update_sections(widgets);
        self.update_view(widgets, sender);
    }
}

/// The configured style of a bar. Tracked, so effects rerun when it changes.
pub(crate) fn bar_style(bar_type: BarType) -> BarStyle {
    let bars = config_manager().config().bars();
    match bar_type {
        BarType::Top => bars.top_bar().style().get(),
        BarType::Bottom => bars.bottom_bar().style().get(),
        BarType::Left => bars.left_bar().style().get(),
        BarType::Right => bars.right_bar().style().get(),
    }
}

/// Whether a section shows anything. Spacers alone don't count.
///
/// This needs `get_visible`, the widget's own flag. `is_visible` also checks the parents, so it
/// is always false in a hidden section, which could then never be shown again.
fn has_visible_content(section: &BoxWithResize) -> bool {
    std::iter::successors(section.first_child(), |child| child.next_sibling())
        .any(|child| child.get_visible() && !child.has_css_class("spacer-widget"))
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

    /// Each section is drawn separately: as a notch in the frame, or as an island without it.
    fn is_split(&self) -> bool {
        self.style == BarStyle::Sections
    }

    fn update_sections(&self, widgets: &BarModelWidgets) {
        let split = self.is_split();

        // A section without anything to show would be an empty island or notch.
        for section in [
            &widgets.start_container,
            &widgets.center_container,
            &widgets.end_container,
        ] {
            section.set_visible(!split || has_visible_content(section));
        }

        // Keeps the islands apart when the bar is full. Notches just merge. The margins are the same on both sides,
        // so the center island stays centered.
        let gap = if split && self.floating { self.gap } else { 0 };
        let center = &widgets.center_container;
        if self.orientation == Orientation::Horizontal {
            center.set_margin_start(gap);
            center.set_margin_end(gap);
        } else {
            center.set_margin_top(gap);
            center.set_margin_bottom(gap);
        }
    }

    /// Build widgets into one of the bar's sections, which has to be empty.
    fn fill_section(
        &self,
        container: &BoxWithResize,
        bar_widgets: Vec<BarWidget>,
        sender: &ComponentSender<Self>,
    ) -> Vec<Box<dyn GenericWidgetController>> {
        bar_widgets
            .iter()
            .map(|item| {
                let controller = Self::build_widget(
                    self.orientation,
                    self.bar_type,
                    self.monitor.clone(),
                    item,
                    sender,
                );
                let widget = controller.root_widget();
                let input = sender.input_sender().clone();
                widget.connect_visible_notify(move |_| {
                    let _ = input.send(BarInput::WidgetVisibilityChanged);
                });
                container.append(&widget);
                controller
            })
            .collect()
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
                        bar_type,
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
                        monitor,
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
                    .launch(VpnIndicatorInit { orientation })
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
