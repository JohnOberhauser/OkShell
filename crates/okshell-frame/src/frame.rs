use crate::bars::bar::{BarInit, BarInput, BarModel, BarOutput, BarType};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use okshell_common::box_with_resize::BoxWithResize;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::bars::{
    BarsStoreFields, FrameStoreFields, HorizontalBarStoreFields, VerticalBarStoreFields,
};
use okshell_config::schema::common::Position;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::menus::{
    MenuAnimation, MenuStoreFields, MenusStoreFields, ScreenshareMenuStoreFields,
    VerticalMenuExpansion,
};
use okshell_config::schema::theme::{
    SizingStoreFields, ThemeAttributesStoreFields, ThemeStoreFields,
};
use reactive_graph::traits::*;
use relm4::gtk::{self, Widget, gdk, glib, prelude::*};
use relm4::prelude::*;
use tracing::info;

use crate::frame_draw_widget::FrameDrawWidget;
use crate::frame_spacer::{FrameSpacerInit, FrameSpacerInput, FrameSpacerModel};
use crate::menu_stack::{MenuStack, RevealOrigin};
use crate::menus::menu::MenuInput::ForwardScreenshareReply;
use crate::menus::menu::{BarVisibility, MenuInit, MenuInput, MenuModel, MenuOutput, MenuType};

const CLOCK_MENU: &str = "clock";
const CLIPBOARD_MENU: &str = "clipboard";
const QUICK_SETTINGS_MENU: &str = "quick_settings";
const APP_LAUNCHER_MENU: &str = "app_launcher";
const SCREENSHOT_MENU: &str = "screenshot";
const NOTIFICATION_MENU: &str = "notification";
const WALLPAPER_MENU: &str = "wallpaper";
const NETWORK_MENU: &str = "network";
const BLUETOOTH_MENU: &str = "bluetooth";
const AUDIO_OUTPUT_MENU: &str = "audio_output";
const AUDIO_INPUT_MENU: &str = "audio_input";
const BATTERY_MENU: &str = "battery";
const SYSTEM_INFO_MENU: &str = "system_info";
const MEDIA_MENU: &str = "media";
const SCREENSHARE_MENU: &str = "screenshare";

pub struct Frame {
    top_bar: Controller<BarModel>,
    bottom_bar: Controller<BarModel>,
    left_bar: Controller<BarModel>,
    right_bar: Controller<BarModel>,
    left_menu_expansion_type: VerticalMenuExpansion,
    right_menu_expansion_type: VerticalMenuExpansion,
    menu_animation: MenuAnimation,
    left_revealed: bool,
    right_revealed: bool,
    top_revealed: bool,
    top_left_revealed: bool,
    top_right_revealed: bool,
    bottom_revealed: bool,
    bottom_left_revealed: bool,
    bottom_right_revealed: bool,
    top_spacer: Controller<FrameSpacerModel>,
    bottom_spacer: Controller<FrameSpacerModel>,
    left_spacer: Controller<FrameSpacerModel>,
    right_spacer: Controller<FrameSpacerModel>,
    clock_menu: Controller<MenuModel>,
    clipboard_menu: Controller<MenuModel>,
    quick_settings_menu: Controller<MenuModel>,
    notification_menu: Controller<MenuModel>,
    screenshot_menu: Controller<MenuModel>,
    app_launcher_menu: Controller<MenuModel>,
    wallpaper_menu: Controller<MenuModel>,
    network_menu: Controller<MenuModel>,
    bluetooth_menu: Controller<MenuModel>,
    audio_output_menu: Controller<MenuModel>,
    audio_input_menu: Controller<MenuModel>,
    battery_menu: Controller<MenuModel>,
    system_info_menu: Controller<MenuModel>,
    media_menu: Controller<MenuModel>,
    screenshare_menu: Controller<MenuModel>,
    bar_visibility: BarVisibility,
    draw_frame: bool,
    top_split: bool,
    bottom_split: bool,
    left_bar_width: i32,
    right_bar_width: i32,
    _effects: EffectScope,
}

#[derive(Debug)]
pub enum FrameInput {
    SetDrawFrame(bool),
    QueueFrameRedraw,
    SetLeftMenuExpansionType(VerticalMenuExpansion),
    SetRightMenuExpansionType(VerticalMenuExpansion),
    SetMenuAnimation(MenuAnimation),
    RepositionMenus(MenuPositions),
    ToggleClockMenu,
    ToggleClipboardMenu,
    ToggleQuickSettingsMenu,
    ToggleNotificationMenu,
    ToggleScreenshotMenu,
    ToggleAppLauncherMenu,
    ToggleWallpaperMenu,
    ToggleNetworkMenu,
    ToggleBluetoothMenu,
    ToggleAudioOutputMenu,
    ToggleAudioInputMenu,
    ToggleBatteryMenu,
    ToggleSystemInfoMenu,
    ToggleMediaMenu,
    CloseMenus,
    ToggleScreenshareMenu(tokio::sync::oneshot::Sender<String>, String),
    BarToggleTop,
    BarToggleBottom,
    BarToggleLeft,
    BarToggleRight,
    BarToggleAll(bool),
    BarRevealAll(bool),
    BarHideAll(bool),
    BarVisibilityChanged(Edge, bool),
    BarSectionsChanged {
        edge: Edge,
        split: bool,
        open_gaps: bool,
    },
    BarWidthChanged(Edge, i32),
    SetEdgeThickness(i32),
}

#[derive(Debug)]
pub enum FrameOutput {}

#[derive(Debug, Clone)]
pub struct MenuPositions {
    clock: Position,
    clipboard: Position,
    quick_settings: Position,
    notification: Position,
    screenshot: Position,
    app_launcher: Position,
    wallpaper: Position,
    network: Position,
    bluetooth: Position,
    audio_output: Position,
    audio_input: Position,
    battery: Position,
    system_info: Position,
    media: Position,
    screenshare: Position,
}

pub struct FrameInit {
    pub monitor: gdk::Monitor,
}

#[relm4::component(pub)]
impl Component for Frame {
    type CommandOutput = ();
    type Input = FrameInput;
    type Output = FrameOutput;
    type Init = FrameInit;

    view! {
        gtk::Window {
            set_css_classes: &["frame-window", "window-opacity"],

            // Fill the window; draw happens in the DrawingArea
            // OkPanel required a hacky fix for fractional scaling.  Might need to do that here at some point.
            #[name = "overlay"]
            gtk::Overlay {
                set_hexpand: true,
                set_vexpand: true,

                add_overlay = &gtk::Box {
                    set_vexpand: true,
                    set_hexpand: true,
                    set_orientation: gtk::Orientation::Vertical,

                    #[name = "top_bar_container"]
                    BoxWithResize::new() -> BoxWithResize {
                        set_hexpand: true,
                        append = &model.top_bar.widget().clone() {},
                    },

                    gtk::Box {
                        set_vexpand: true,
                        set_hexpand: true,
                        set_orientation: gtk::Orientation::Horizontal,

                        #[name = "left_bar_and_menu_container"]
                        BoxWithResize::new() -> BoxWithResize {

                            #[name = "left_bar_container"]
                            append = &BoxWithResize::new() -> BoxWithResize {
                                append = &model.left_bar.widget().clone() {},
                            },

                            #[name = "left_revealer_container"]
                            append = &BoxWithResize::new() -> BoxWithResize {

                                append = &gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_vexpand: true,
                                    set_hexpand: false,

                                    #[name = "top_left_expander"]
                                    BoxWithResize::new() -> BoxWithResize {
                                        set_hexpand: true,
                                        #[watch]
                                        set_vexpand: match model.left_menu_expansion_type {
                                            VerticalMenuExpansion::AlwaysExpanded => {false}
                                            VerticalMenuExpansion::ExpandBothWays => {true}
                                            VerticalMenuExpansion::ExpandDown => {false}
                                            VerticalMenuExpansion::ExpandUp => {true}
                                        },
                                    },

                                    #[name = "left_stack"]
                                    MenuStack::new(RevealOrigin::Left) -> MenuStack {
                                        #[watch]
                                        set_animation: model.menu_animation,
                                        #[watch]
                                        set_cross_align: match model.left_menu_expansion_type {
                                            VerticalMenuExpansion::AlwaysExpanded => gtk::Align::Start,
                                            VerticalMenuExpansion::ExpandBothWays => gtk::Align::Center,
                                            VerticalMenuExpansion::ExpandDown => gtk::Align::Start,
                                            VerticalMenuExpansion::ExpandUp => gtk::Align::End,
                                        },
                                        // The spacers above/below decide where extra space goes, so
                                        // the stack must not grab a share of it (shows as padding).
                                        #[watch]
                                        set_vexpand_override: match model.left_menu_expansion_type {
                                            VerticalMenuExpansion::AlwaysExpanded => None,
                                            _ => Some(false),
                                        },
                                        #[watch]
                                        set_revealed: model.left_revealed,
                                    },

                                    #[name = "bottom_left_expander"]
                                    BoxWithResize::new() -> BoxWithResize {
                                        set_hexpand: true,
                                        #[watch]
                                        set_vexpand: match model.left_menu_expansion_type {
                                            VerticalMenuExpansion::AlwaysExpanded => {false}
                                            VerticalMenuExpansion::ExpandBothWays => {true}
                                            VerticalMenuExpansion::ExpandDown => {true}
                                            VerticalMenuExpansion::ExpandUp => {false}
                                        },
                                    },
                                },
                            },
                        },

                        gtk::Box {
                            set_orientation: gtk::Orientation::Horizontal,
                            set_hexpand: true,

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: false,

                                // This box is required to prevent the top and bottom menus
                                // from matching each other's width if one is larger than the other
                                gtk::Box {

                                    #[name = "top_left_revealer_container"]
                                    BoxWithResize::new() -> BoxWithResize {

                                        #[name = "top_left_stack"]
                                        append = &MenuStack::new(RevealOrigin::TopLeft) -> MenuStack {
                                            // Or the spacer between the top and bottom menus shares its space.
                                            set_vexpand_override: Some(false),
                                            #[watch]
                                            set_animation: model.menu_animation,
                                            #[watch]
                                            set_revealed: model.top_left_revealed,
                                        },
                                    },

                                    gtk::Box {
                                        set_hexpand: true,
                                    },
                                },

                                gtk::Box {
                                    set_height_request: 200,
                                    set_vexpand: true,
                                },

                                // This box is required to prevent the top and bottom menus
                                // from matching each other's width if one is larger than the other
                                gtk::Box {

                                    #[name = "bottom_left_revealer_container"]
                                    BoxWithResize::new() -> BoxWithResize {

                                        #[name = "bottom_left_stack"]
                                        append = &MenuStack::new(RevealOrigin::BottomLeft) -> MenuStack {
                                            // Or the spacer between the top and bottom menus shares its space.
                                            set_vexpand_override: Some(false),
                                            #[watch]
                                            set_animation: model.menu_animation,
                                            #[watch]
                                            set_revealed: model.bottom_left_revealed,
                                        },
                                    },

                                    gtk::Box {
                                        set_hexpand: true,
                                    },
                                },
                            },

                            gtk::Box {
                                set_hexpand: true,
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: false,

                                // This box is required to prevent the top and bottom menus
                                // from matching each other's width if one is larger than the other
                                gtk::Box {

                                    gtk::Box {
                                        set_hexpand: true,
                                    },

                                    #[name = "top_revealer_container"]
                                    BoxWithResize::new() -> BoxWithResize {

                                        #[name = "top_stack"]
                                        append = &MenuStack::new(RevealOrigin::Top) -> MenuStack {
                                            // Or the spacer between the top and bottom menus shares its space.
                                            set_vexpand_override: Some(false),
                                            #[watch]
                                            set_animation: model.menu_animation,
                                            #[watch]
                                            set_revealed: model.top_revealed,
                                        },
                                    },

                                    gtk::Box {
                                        set_hexpand: true,
                                    },
                                },

                                gtk::Box {
                                    set_height_request: 200,
                                    set_vexpand: true,
                                },

                                // This box is required to prevent the top and bottom menus
                                // from matching each other's width if one is larger than the other
                                gtk::Box {

                                    gtk::Box {
                                        set_hexpand: true,
                                    },

                                    #[name = "bottom_revealer_container"]
                                    BoxWithResize::new() -> BoxWithResize {

                                        #[name = "bottom_stack"]
                                        append = &MenuStack::new(RevealOrigin::Bottom) -> MenuStack {
                                            // Or the spacer between the top and bottom menus shares its space.
                                            set_vexpand_override: Some(false),
                                            #[watch]
                                            set_animation: model.menu_animation,
                                            #[watch]
                                            set_revealed: model.bottom_revealed,
                                        },
                                    },

                                    gtk::Box {
                                        set_hexpand: true,
                                    },
                                },
                            },

                            gtk::Box {
                                set_hexpand: true,
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: false,

                                // This box is required to prevent the top and bottom menus
                                // from matching each other's width if one is larger than the other
                                gtk::Box {

                                    gtk::Box {
                                        set_hexpand: true,
                                    },

                                    #[name = "top_right_revealer_container"]
                                    BoxWithResize::new() -> BoxWithResize {

                                        #[name = "top_right_stack"]
                                        append = &MenuStack::new(RevealOrigin::TopRight) -> MenuStack {
                                            // Or the spacer between the top and bottom menus shares its space.
                                            set_vexpand_override: Some(false),
                                            #[watch]
                                            set_animation: model.menu_animation,
                                            #[watch]
                                            set_revealed: model.top_right_revealed,
                                        },
                                    },
                                },

                                gtk::Box {
                                    set_height_request: 200,
                                    set_vexpand: true,
                                },

                                // This box is required to prevent the top and bottom menus
                                // from matching each other's width if one is larger than the other
                                gtk::Box {

                                    gtk::Box {
                                        set_hexpand: true,
                                    },

                                    #[name = "bottom_right_revealer_container"]
                                    BoxWithResize::new() -> BoxWithResize {

                                        #[name = "bottom_right_stack"]
                                        append = &MenuStack::new(RevealOrigin::BottomRight) -> MenuStack {
                                            // Or the spacer between the top and bottom menus shares its space.
                                            set_vexpand_override: Some(false),
                                            #[watch]
                                            set_animation: model.menu_animation,
                                            #[watch]
                                            set_revealed: model.bottom_right_revealed,
                                        },
                                    },
                                },
                            },
                        },

                        #[name = "right_bar_and_menu_container"]
                        BoxWithResize::new() -> BoxWithResize {

                            #[name = "right_revealer_container"]
                            append = &BoxWithResize::new() -> BoxWithResize {

                                append = &gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_vexpand: true,
                                    set_hexpand: false,

                                    #[name = "top_right_expander"]
                                    BoxWithResize::new() -> BoxWithResize {
                                        set_hexpand: true,
                                        #[watch]
                                        set_vexpand: match model.right_menu_expansion_type {
                                            VerticalMenuExpansion::AlwaysExpanded => {false}
                                            VerticalMenuExpansion::ExpandBothWays => {true}
                                            VerticalMenuExpansion::ExpandDown => {false}
                                            VerticalMenuExpansion::ExpandUp => {true}
                                        },
                                    },

                                    #[name = "right_stack"]
                                    MenuStack::new(RevealOrigin::Right) -> MenuStack {
                                        #[watch]
                                        set_animation: model.menu_animation,
                                        #[watch]
                                        set_cross_align: match model.right_menu_expansion_type {
                                            VerticalMenuExpansion::AlwaysExpanded => gtk::Align::Start,
                                            VerticalMenuExpansion::ExpandBothWays => gtk::Align::Center,
                                            VerticalMenuExpansion::ExpandDown => gtk::Align::Start,
                                            VerticalMenuExpansion::ExpandUp => gtk::Align::End,
                                        },
                                        // The spacers above/below decide where extra space goes, so
                                        // the stack must not grab a share of it (shows as padding).
                                        #[watch]
                                        set_vexpand_override: match model.right_menu_expansion_type {
                                            VerticalMenuExpansion::AlwaysExpanded => None,
                                            _ => Some(false),
                                        },
                                        #[watch]
                                        set_revealed: model.right_revealed,
                                    },

                                    #[name = "bottom_right_expander"]
                                    BoxWithResize::new() -> BoxWithResize {
                                        set_hexpand: true,
                                        #[watch]
                                        set_vexpand: match model.right_menu_expansion_type {
                                            VerticalMenuExpansion::AlwaysExpanded => {false}
                                            VerticalMenuExpansion::ExpandBothWays => {true}
                                            VerticalMenuExpansion::ExpandDown => {true}
                                            VerticalMenuExpansion::ExpandUp => {false}
                                        },
                                    },
                                },
                            },

                            #[name = "right_bar_container"]
                            append = &BoxWithResize::new() -> BoxWithResize {
                                append = &model.right_bar.widget().clone() {},
                            },
                        },
                    },

                    #[name = "bottom_bar_container"]
                    BoxWithResize::new() -> BoxWithResize {
                        set_hexpand: true,

                        append = &model.bottom_bar.widget().clone() {},
                    },
                },

                #[name = "frame_draw_widget"]
                FrameDrawWidget::new() -> FrameDrawWidget {
                    set_hexpand: true,
                    set_vexpand: true,
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        info!(
            monitor = params.monitor.connector().unwrap().to_string(),
            "Initializing frame"
        );

        root.init_layer_shell();
        root.set_monitor(Some(&params.monitor));
        root.set_namespace(Some("okshell-frame"));
        root.set_layer(Layer::Top);
        root.set_exclusive_zone(-1);
        root.set_anchor(Edge::Top, true);
        root.set_anchor(Edge::Bottom, true);
        root.set_anchor(Edge::Left, true);
        root.set_anchor(Edge::Right, true);
        root.set_decorated(false);
        root.set_visible(true);

        let base_config = config_manager().config();
        let untracked_config = base_config.clone().get_untracked();

        let left_menu_expansion_type = untracked_config.menus.left_menu_expansion_type;
        let right_menu_expansion_type = untracked_config.menus.right_menu_expansion_type;
        let menu_animation = untracked_config.menus.animation;

        let top_bar: Controller<BarModel> =
            Self::build_bar(&sender, BarType::Top, params.monitor.clone());
        let bottom_bar: Controller<BarModel> =
            Self::build_bar(&sender, BarType::Bottom, params.monitor.clone());
        let left_bar: Controller<BarModel> =
            Self::build_bar(&sender, BarType::Left, params.monitor.clone());
        let right_bar: Controller<BarModel> =
            Self::build_bar(&sender, BarType::Right, params.monitor.clone());

        let calendar_menu = Self::build_menu(&sender, MenuType::Clock);
        let clipboard_menu = Self::build_menu(&sender, MenuType::Clipboard);
        let main_menu = Self::build_menu(&sender, MenuType::QuickSettings);
        let notification_menu = Self::build_menu(&sender, MenuType::Notifications);
        let screenshot_menu = Self::build_menu(&sender, MenuType::Screenshot);
        let app_launcher_menu = Self::build_menu(&sender, MenuType::AppLauncher);
        let wallpaper_menu = Self::build_menu(&sender, MenuType::Wallpaper);
        let network_menu = Self::build_menu(&sender, MenuType::Network);
        let bluetooth_menu = Self::build_menu(&sender, MenuType::Bluetooth);
        let audio_output_menu = Self::build_menu(&sender, MenuType::AudioOutput);
        let audio_input_menu = Self::build_menu(&sender, MenuType::AudioInput);
        let battery_menu = Self::build_menu(&sender, MenuType::Battery);
        let system_info_menu = Self::build_menu(&sender, MenuType::SystemInfo);
        let media_menu = Self::build_menu(&sender, MenuType::Media);
        let screenshare_menu = Self::build_menu(&sender, MenuType::Screenshare);

        let mut effects = EffectScope::new();

        let config = base_config.clone();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config.clone();
            let enable_frame = config.bars().frame().enable_frame().get();
            sender_clone.input(FrameInput::SetDrawFrame(enable_frame));
        });

        let config = base_config.clone();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config.clone();
            let thickness = config.bars().frame().edge_thickness().get();
            sender_clone.input(FrameInput::SetEdgeThickness(thickness));
        });

        let config = base_config.clone();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config.clone();
            let expansion_type = config.menus().left_menu_expansion_type().get();
            sender_clone.input(FrameInput::SetLeftMenuExpansionType(expansion_type));
        });

        let config = base_config.clone();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config.clone();
            let expansion_type = config.menus().right_menu_expansion_type().get();
            sender_clone.input(FrameInput::SetRightMenuExpansionType(expansion_type));
        });

        let config = base_config.clone();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config.clone();
            let animation = config.menus().animation().get();
            sender_clone.input(FrameInput::SetMenuAnimation(animation));
        });

        let menu_config = base_config.clone();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let menus = menu_config.clone().menus();
            sender_clone.input(FrameInput::RepositionMenus(MenuPositions {
                clock: menus.clone().clock_menu().position().get(),
                clipboard: menus.clone().clipboard_menu().position().get(),
                quick_settings: menus.clone().quick_settings_menu().position().get(),
                notification: menus.clone().notification_menu().position().get(),
                screenshot: menus.clone().screenshot_menu().position().get(),
                app_launcher: menus.clone().app_launcher_menu().position().get(),
                wallpaper: menus.clone().wallpaper_menu().position().get(),
                network: menus.clone().network_menu().position().get(),
                bluetooth: menus.clone().bluetooth_menu().position().get(),
                audio_output: menus.clone().audio_output_menu().position().get(),
                audio_input: menus.clone().audio_input_menu().position().get(),
                battery: menus.clone().battery_menu().position().get(),
                system_info: menus.clone().system_info_menu().position().get(),
                media: menus.clone().media_menu().position().get(),
                screenshare: menus.clone().screenshare_menu().position().get(),
            }));
        });

        let monitor_clone = params.monitor.clone();
        let top_spacer = FrameSpacerModel::builder()
            .launch(FrameSpacerInit {
                bar_type: BarType::Top,
                monitor: monitor_clone,
            })
            .detach();
        let monitor_clone = params.monitor.clone();
        let bottom_spacer = FrameSpacerModel::builder()
            .launch(FrameSpacerInit {
                bar_type: BarType::Bottom,
                monitor: monitor_clone,
            })
            .detach();
        let monitor_clone = params.monitor.clone();
        let left_spacer = FrameSpacerModel::builder()
            .launch(FrameSpacerInit {
                bar_type: BarType::Left,
                monitor: monitor_clone,
            })
            .detach();
        let monitor_clone = params.monitor.clone();
        let right_spacer = FrameSpacerModel::builder()
            .launch(FrameSpacerInit {
                bar_type: BarType::Right,
                monitor: monitor_clone,
            })
            .detach();

        let top_sender = top_spacer.sender().clone();
        let bottom_sender = bottom_spacer.sender().clone();
        let left_sender = left_spacer.sender().clone();
        let right_sender = right_spacer.sender().clone();
        effects.push(move |_| {
            let border_width = config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .border_width()
                .get();
            top_sender.emit(FrameSpacerInput::BorderHeightUpdated(border_width));
            bottom_sender.emit(FrameSpacerInput::BorderHeightUpdated(border_width));
            left_sender.emit(FrameSpacerInput::BorderWidthUpdated(border_width));
            right_sender.emit(FrameSpacerInput::BorderWidthUpdated(border_width));
        });

        let model = Frame {
            top_bar,
            bottom_bar,
            left_bar,
            right_bar,
            left_menu_expansion_type,
            right_menu_expansion_type,
            menu_animation,
            left_revealed: false,
            right_revealed: false,
            top_revealed: false,
            top_left_revealed: false,
            top_right_revealed: false,
            bottom_revealed: false,
            bottom_left_revealed: false,
            bottom_right_revealed: false,
            top_spacer,
            bottom_spacer,
            left_spacer,
            right_spacer,
            clock_menu: calendar_menu,
            clipboard_menu,
            quick_settings_menu: main_menu,
            notification_menu,
            screenshot_menu,
            app_launcher_menu,
            wallpaper_menu,
            network_menu,
            bluetooth_menu,
            audio_output_menu,
            audio_input_menu,
            battery_menu,
            system_info_menu,
            media_menu,
            screenshare_menu,
            bar_visibility: BarVisibility::default(),
            draw_frame: untracked_config.bars.frame.enable_frame,
            top_split: false,
            bottom_split: false,
            left_bar_width: 0,
            right_bar_width: 0,
            _effects: effects,
        };

        let widgets = view_output!();

        model.attach_resize_listeners(&widgets, &sender);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            FrameInput::SetDrawFrame(draw_frame) => {
                self.draw_frame = draw_frame;
                widgets
                    .frame_draw_widget
                    .update_style(|s| s.draw_frame = draw_frame);
                if draw_frame {
                    root.remove_css_class("frame-hidden");
                } else {
                    root.add_css_class("frame-hidden");
                }
                self.align_center_menus(widgets);
            }
            FrameInput::QueueFrameRedraw => {
                widgets.frame_draw_widget.queue_draw();
            }
            FrameInput::SetLeftMenuExpansionType(expansion_type) => {
                self.left_menu_expansion_type = expansion_type;
            }
            FrameInput::SetRightMenuExpansionType(expansion_type) => {
                self.right_menu_expansion_type = expansion_type;
            }
            FrameInput::SetMenuAnimation(animation) => {
                self.menu_animation = animation;
            }
            FrameInput::RepositionMenus(positions) => {
                sender.input(FrameInput::CloseMenus);
                self.apply_left_and_right_side_children(widgets, positions);
            }
            FrameInput::ToggleClockMenu => {
                self.toggle_menu(CLOCK_MENU, widgets);
            }
            FrameInput::ToggleClipboardMenu => {
                self.toggle_menu(CLIPBOARD_MENU, widgets);
            }
            FrameInput::ToggleQuickSettingsMenu => {
                self.toggle_menu(QUICK_SETTINGS_MENU, widgets);
            }
            FrameInput::ToggleNotificationMenu => {
                self.toggle_menu(NOTIFICATION_MENU, widgets);
            }
            FrameInput::ToggleScreenshotMenu => {
                self.toggle_menu(SCREENSHOT_MENU, widgets);
            }
            FrameInput::ToggleAppLauncherMenu => {
                self.toggle_menu(APP_LAUNCHER_MENU, widgets);
            }
            FrameInput::ToggleWallpaperMenu => {
                self.toggle_menu(WALLPAPER_MENU, widgets);
            }
            FrameInput::ToggleNetworkMenu => {
                self.toggle_menu(NETWORK_MENU, widgets);
            }
            FrameInput::ToggleBluetoothMenu => {
                self.toggle_menu(BLUETOOTH_MENU, widgets);
            }
            FrameInput::ToggleAudioOutputMenu => {
                self.toggle_menu(AUDIO_OUTPUT_MENU, widgets);
            }
            FrameInput::ToggleAudioInputMenu => {
                self.toggle_menu(AUDIO_INPUT_MENU, widgets);
            }
            FrameInput::ToggleBatteryMenu => {
                self.toggle_menu(BATTERY_MENU, widgets);
            }
            FrameInput::ToggleSystemInfoMenu => {
                self.toggle_menu(SYSTEM_INFO_MENU, widgets);
            }
            FrameInput::ToggleMediaMenu => {
                self.toggle_menu(MEDIA_MENU, widgets);
            }
            FrameInput::ToggleScreenshareMenu(reply, payload) => {
                // It could still be open for another request, and toggling it
                // would hide it.
                self.close_menus();
                self.screenshare_menu
                    .emit(ForwardScreenshareReply(reply, payload));
                self.toggle_menu(SCREENSHARE_MENU, widgets);
            }
            FrameInput::CloseMenus => self.close_menus(),
            FrameInput::BarToggleTop => {
                self.top_bar.sender().emit(BarInput::ToggleRevealed);
                self.top_spacer
                    .sender()
                    .emit(FrameSpacerInput::ToggleRevealed);
            }
            FrameInput::BarToggleBottom => {
                self.bottom_bar.sender().emit(BarInput::ToggleRevealed);
                self.bottom_spacer
                    .sender()
                    .emit(FrameSpacerInput::ToggleRevealed);
            }
            FrameInput::BarToggleLeft => {
                self.left_bar.sender().emit(BarInput::ToggleRevealed);
                self.left_spacer
                    .sender()
                    .emit(FrameSpacerInput::ToggleRevealed);
            }
            FrameInput::BarToggleRight => {
                self.right_bar.sender().emit(BarInput::ToggleRevealed);
                self.right_spacer
                    .sender()
                    .emit(FrameSpacerInput::ToggleRevealed);
            }
            FrameInput::BarToggleAll(exclude_hidden_by_default) => {
                if exclude_hidden_by_default {
                    if config_manager()
                        .config()
                        .bars()
                        .top_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.top_bar.sender().emit(BarInput::ToggleRevealed);
                        self.top_spacer
                            .sender()
                            .emit(FrameSpacerInput::ToggleRevealed);
                    }
                    if config_manager()
                        .config()
                        .bars()
                        .bottom_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.bottom_bar.sender().emit(BarInput::ToggleRevealed);
                        self.bottom_spacer
                            .sender()
                            .emit(FrameSpacerInput::ToggleRevealed);
                    }
                    if config_manager()
                        .config()
                        .bars()
                        .left_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.left_bar.sender().emit(BarInput::ToggleRevealed);
                        self.left_spacer
                            .sender()
                            .emit(FrameSpacerInput::ToggleRevealed);
                    }
                    if config_manager()
                        .config()
                        .bars()
                        .right_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.right_bar.sender().emit(BarInput::ToggleRevealed);
                        self.right_spacer
                            .sender()
                            .emit(FrameSpacerInput::ToggleRevealed);
                    }
                } else {
                    self.top_bar.sender().emit(BarInput::ToggleRevealed);
                    self.bottom_bar.sender().emit(BarInput::ToggleRevealed);
                    self.left_bar.sender().emit(BarInput::ToggleRevealed);
                    self.right_bar.sender().emit(BarInput::ToggleRevealed);
                    self.top_spacer
                        .sender()
                        .emit(FrameSpacerInput::ToggleRevealed);
                    self.bottom_spacer
                        .sender()
                        .emit(FrameSpacerInput::ToggleRevealed);
                    self.left_spacer
                        .sender()
                        .emit(FrameSpacerInput::ToggleRevealed);
                    self.right_spacer
                        .sender()
                        .emit(FrameSpacerInput::ToggleRevealed);
                }
            }
            FrameInput::BarRevealAll(exclude_hidden_by_default) => {
                if exclude_hidden_by_default {
                    if config_manager()
                        .config()
                        .bars()
                        .top_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.top_bar.sender().emit(BarInput::SetRevealed(true));
                        self.top_spacer
                            .sender()
                            .emit(FrameSpacerInput::SetRevealed(true));
                    }
                    if config_manager()
                        .config()
                        .bars()
                        .bottom_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.bottom_bar.sender().emit(BarInput::SetRevealed(true));
                        self.bottom_spacer
                            .sender()
                            .emit(FrameSpacerInput::SetRevealed(true));
                    }
                    if config_manager()
                        .config()
                        .bars()
                        .left_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.left_bar.sender().emit(BarInput::SetRevealed(true));
                        self.left_spacer
                            .sender()
                            .emit(FrameSpacerInput::SetRevealed(true));
                    }
                    if config_manager()
                        .config()
                        .bars()
                        .right_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.right_bar.sender().emit(BarInput::SetRevealed(true));
                        self.right_spacer
                            .sender()
                            .emit(FrameSpacerInput::SetRevealed(true));
                    }
                } else {
                    self.top_bar.sender().emit(BarInput::SetRevealed(true));
                    self.bottom_bar.sender().emit(BarInput::SetRevealed(true));
                    self.left_bar.sender().emit(BarInput::SetRevealed(true));
                    self.right_bar.sender().emit(BarInput::SetRevealed(true));
                    self.top_spacer
                        .sender()
                        .emit(FrameSpacerInput::SetRevealed(true));
                    self.bottom_spacer
                        .sender()
                        .emit(FrameSpacerInput::SetRevealed(true));
                    self.left_spacer
                        .sender()
                        .emit(FrameSpacerInput::SetRevealed(true));
                    self.right_spacer
                        .sender()
                        .emit(FrameSpacerInput::SetRevealed(true));
                }
            }
            FrameInput::BarHideAll(exclude_hidden_by_default) => {
                if exclude_hidden_by_default {
                    if config_manager()
                        .config()
                        .bars()
                        .top_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.top_bar.sender().emit(BarInput::SetRevealed(false));
                        self.top_spacer
                            .sender()
                            .emit(FrameSpacerInput::SetRevealed(false));
                    }
                    if config_manager()
                        .config()
                        .bars()
                        .bottom_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.bottom_bar.sender().emit(BarInput::SetRevealed(false));
                        self.bottom_spacer
                            .sender()
                            .emit(FrameSpacerInput::SetRevealed(false));
                    }
                    if config_manager()
                        .config()
                        .bars()
                        .left_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.left_bar.sender().emit(BarInput::SetRevealed(false));
                        self.left_spacer
                            .sender()
                            .emit(FrameSpacerInput::SetRevealed(false));
                    }
                    if config_manager()
                        .config()
                        .bars()
                        .right_bar()
                        .reveal_by_default()
                        .get_untracked()
                    {
                        self.right_bar.sender().emit(BarInput::SetRevealed(false));
                        self.right_spacer
                            .sender()
                            .emit(FrameSpacerInput::SetRevealed(false));
                    }
                } else {
                    self.top_bar.sender().emit(BarInput::SetRevealed(false));
                    self.bottom_bar.sender().emit(BarInput::SetRevealed(false));
                    self.left_bar.sender().emit(BarInput::SetRevealed(false));
                    self.right_bar.sender().emit(BarInput::SetRevealed(false));
                    self.top_spacer
                        .sender()
                        .emit(FrameSpacerInput::SetRevealed(false));
                    self.bottom_spacer
                        .sender()
                        .emit(FrameSpacerInput::SetRevealed(false));
                    self.left_spacer
                        .sender()
                        .emit(FrameSpacerInput::SetRevealed(false));
                    self.right_spacer
                        .sender()
                        .emit(FrameSpacerInput::SetRevealed(false));
                }
            }
            FrameInput::SetEdgeThickness(thickness) => {
                widgets
                    .frame_draw_widget
                    .update_style(|s| s.edge_thickness = thickness.max(0) as f64);
            }
            FrameInput::BarSectionsChanged {
                edge,
                split,
                open_gaps,
            } => {
                let sections = if split {
                    self.bar(edge).map(Self::bar_sections)
                } else {
                    None
                };
                widgets
                    .frame_draw_widget
                    .set_bar_sections(edge, sections, open_gaps);
                match edge {
                    Edge::Top => self.top_split = split,
                    Edge::Bottom => self.bottom_split = split,
                    _ => {}
                }
                self.align_center_menus(widgets);
            }
            FrameInput::BarWidthChanged(edge, width) => {
                if edge == Edge::Left {
                    self.left_bar_width = width;
                } else {
                    self.right_bar_width = width;
                }
                self.align_center_menus(widgets);
            }
            FrameInput::BarVisibilityChanged(edge, visible) => {
                match edge {
                    Edge::Top => self.bar_visibility.top = visible,
                    Edge::Bottom => self.bar_visibility.bottom = visible,
                    Edge::Left => self.bar_visibility.left = visible,
                    Edge::Right => self.bar_visibility.right = visible,
                    _ => {}
                }
                for menu in self.menus() {
                    menu.emit(MenuInput::SetBarVisibility(self.bar_visibility));
                }
            }
        }
        self.update_view(widgets, sender);
    }
}

impl Frame {
    /// Line the top and bottom center menus up with the center notch.
    ///
    /// The menus are centered between the side bars, but the notch is centered on the screen, so
    /// side bars of different widths would leave them out of line.
    fn align_center_menus(&self, widgets: &FrameWidgets) {
        let offset = |split: bool| {
            if split && self.draw_frame {
                self.right_bar_width - self.left_bar_width
            } else {
                0
            }
        };
        // A margin on one side moves the centered menu by half of it.
        let align = |container: &BoxWithResize, difference: i32| {
            container.set_margin_start(difference.max(0));
            container.set_margin_end((-difference).max(0));
        };
        let top = offset(self.top_split);
        let bottom = offset(self.bottom_split);
        align(&widgets.top_revealer_container, top);
        align(&widgets.bottom_revealer_container, bottom);
        // The drawing has to match the layout.
        widgets.frame_draw_widget.update_style(|s| {
            s.top_menu_offset = top as f64 / 2.0;
            s.bottom_menu_offset = bottom as f64 / 2.0;
        });
    }

    fn bar(&self, edge: Edge) -> Option<&Controller<BarModel>> {
        match edge {
            Edge::Top => Some(&self.top_bar),
            Edge::Bottom => Some(&self.bottom_bar),
            Edge::Left => Some(&self.left_bar),
            Edge::Right => Some(&self.right_bar),
            _ => None,
        }
    }

    fn bar_sections(bar: &Controller<BarModel>) -> [Widget; 3] {
        let widgets = bar.widgets();
        [
            widgets.start_container.clone().upcast(),
            widgets.center_container.clone().upcast(),
            widgets.end_container.clone().upcast(),
        ]
    }

    fn menus(&self) -> [&Controller<MenuModel>; 15] {
        self.named_menus().map(|(_, menu)| menu)
    }

    fn named_menus(&self) -> [(&'static str, &Controller<MenuModel>); 15] {
        [
            (CLOCK_MENU, &self.clock_menu),
            (CLIPBOARD_MENU, &self.clipboard_menu),
            (QUICK_SETTINGS_MENU, &self.quick_settings_menu),
            (NOTIFICATION_MENU, &self.notification_menu),
            (SCREENSHOT_MENU, &self.screenshot_menu),
            (APP_LAUNCHER_MENU, &self.app_launcher_menu),
            (WALLPAPER_MENU, &self.wallpaper_menu),
            (NETWORK_MENU, &self.network_menu),
            (BLUETOOTH_MENU, &self.bluetooth_menu),
            (AUDIO_OUTPUT_MENU, &self.audio_output_menu),
            (AUDIO_INPUT_MENU, &self.audio_input_menu),
            (BATTERY_MENU, &self.battery_menu),
            (SYSTEM_INFO_MENU, &self.system_info_menu),
            (MEDIA_MENU, &self.media_menu),
            (SCREENSHARE_MENU, &self.screenshare_menu),
        ]
    }

    fn close_menus(&mut self) {
        self.right_revealed = false;
        self.left_revealed = false;
        self.top_revealed = false;
        self.top_left_revealed = false;
        self.top_right_revealed = false;
        self.bottom_revealed = false;
        self.bottom_left_revealed = false;
        self.bottom_right_revealed = false;

        for menu in self.menus() {
            menu.sender()
                .send(MenuInput::RevealChanged(false))
                .unwrap_or_default();
        }
    }

    fn toggle_menu(&mut self, name: &str, widgets: &mut FrameWidgets) {
        let mut now_visible = true;
        let in_left = widgets.left_stack.child_by_name(name).is_some();
        let in_right = widgets.right_stack.child_by_name(name).is_some();
        let in_top = widgets.top_stack.child_by_name(name).is_some();
        let in_top_left = widgets.top_left_stack.child_by_name(name).is_some();
        let in_top_right = widgets.top_right_stack.child_by_name(name).is_some();
        let in_bottom = widgets.bottom_stack.child_by_name(name).is_some();
        let in_bottom_left = widgets.bottom_left_stack.child_by_name(name).is_some();
        let in_bottom_right = widgets.bottom_right_stack.child_by_name(name).is_some();

        let left_revealed = self.left_revealed;
        let right_revealed = self.right_revealed;
        let top_revealed = self.top_revealed;
        let top_left_revealed = self.top_left_revealed;
        let top_right_revealed = self.top_right_revealed;
        let bottom_revealed = self.bottom_revealed;
        let bottom_left_revealed = self.bottom_left_revealed;
        let bottom_right_revealed = self.bottom_right_revealed;

        self.left_revealed = false;
        self.right_revealed = false;
        self.top_revealed = false;
        self.top_left_revealed = false;
        self.top_right_revealed = false;
        self.bottom_revealed = false;
        self.bottom_left_revealed = false;
        self.bottom_right_revealed = false;

        if in_left {
            if let Some(visible) = widgets.left_stack.visible_child_name() {
                if visible.as_str() == name {
                    self.left_revealed = !left_revealed;
                    now_visible = self.left_revealed;
                } else {
                    widgets.left_stack.set_visible_child_name(name);
                    self.left_revealed = true;
                }
            }
        } else if in_right {
            if let Some(visible) = widgets.right_stack.visible_child_name() {
                if visible.as_str() == name {
                    self.right_revealed = !right_revealed;
                    now_visible = self.right_revealed;
                } else {
                    widgets.right_stack.set_visible_child_name(name);
                    self.right_revealed = true;
                }
            }
        } else if in_top {
            if let Some(visible) = widgets.top_stack.visible_child_name() {
                if visible.as_str() == name {
                    self.top_revealed = !top_revealed;
                    now_visible = self.top_revealed;
                } else {
                    widgets.top_stack.set_visible_child_name(name);
                    self.top_revealed = true;
                }
            }
        } else if in_top_left {
            if let Some(visible) = widgets.top_left_stack.visible_child_name() {
                if visible.as_str() == name {
                    self.top_left_revealed = !top_left_revealed;
                    now_visible = self.top_left_revealed;
                } else {
                    widgets.top_left_stack.set_visible_child_name(name);
                    self.top_left_revealed = true;
                }
            }
        } else if in_top_right {
            if let Some(visible) = widgets.top_right_stack.visible_child_name() {
                if visible.as_str() == name {
                    self.top_right_revealed = !top_right_revealed;
                    now_visible = self.top_right_revealed;
                } else {
                    widgets.top_right_stack.set_visible_child_name(name);
                    self.top_right_revealed = true;
                }
            }
        } else if in_bottom {
            if let Some(visible) = widgets.bottom_stack.visible_child_name() {
                if visible.as_str() == name {
                    self.bottom_revealed = !bottom_revealed;
                    now_visible = self.bottom_revealed;
                } else {
                    widgets.bottom_stack.set_visible_child_name(name);
                    self.bottom_revealed = true;
                }
            }
        } else if in_bottom_left {
            if let Some(visible) = widgets.bottom_left_stack.visible_child_name() {
                if visible.as_str() == name {
                    self.bottom_left_revealed = !bottom_left_revealed;
                    now_visible = self.bottom_left_revealed;
                } else {
                    widgets.bottom_left_stack.set_visible_child_name(name);
                    self.bottom_left_revealed = true;
                }
            }
        } else if in_bottom_right
            && let Some(visible) = widgets.bottom_right_stack.visible_child_name()
        {
            if visible.as_str() == name {
                self.bottom_right_revealed = !bottom_right_revealed;
                now_visible = self.bottom_right_revealed;
            } else {
                widgets.bottom_right_stack.set_visible_child_name(name);
                self.bottom_right_revealed = true;
            }
        }

        for (menu_name, menu) in self.named_menus() {
            menu.sender()
                .send(MenuInput::RevealChanged(menu_name == name && now_visible))
                .unwrap_or_default();
        }
    }

    // Can't use sender for this.  Must queue redraw in the callback.  Otherwise, there is a slight
    // delay and the frame isn't draw immediately.
    fn attach_resize_listeners(&self, widgets: &FrameWidgets, sender: &ComponentSender<Self>) {
        // The sections can change size, appear or disappear without the bar itself changing.
        for bar in [
            &self.top_bar,
            &self.bottom_bar,
            &self.left_bar,
            &self.right_bar,
        ] {
            for section in Self::bar_sections(bar) {
                let frame_widget = widgets.frame_draw_widget.clone();
                section.connect_local("resized", false, move |_| {
                    frame_widget.queue_draw();
                    None
                });
                let frame_widget = widgets.frame_draw_widget.clone();
                section.connect_map(move |_| frame_widget.queue_draw());
                let frame_widget = widgets.frame_draw_widget.clone();
                section.connect_unmap(move |_| frame_widget.queue_draw());
            }
        }

        let frame_widget = widgets.frame_draw_widget.clone();
        let top_sender = self.top_spacer.sender().clone();
        widgets
            .top_bar_container
            .connect_local("resized", false, move |values| {
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget.update_style(|s| s.top_thickness = height as f64);
                let _ = top_sender.send(FrameSpacerInput::HeightUpdated(height));
                None
            });

        let frame_widget = widgets.frame_draw_widget.clone();
        let bottom_sender = self.bottom_spacer.sender().clone();
        widgets
            .bottom_bar_container
            .connect_local("resized", false, move |values| {
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget.update_style(|s| s.bottom_thickness = height as f64);
                let _ = bottom_sender.send(FrameSpacerInput::HeightUpdated(height));
                None
            });

        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.left_bar_and_menu_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                frame_widget.update_style(|s| s.left_thickness = width as f64);
                None
            },
        );
        let left_sender = self.left_spacer.sender().clone();
        let frame_sender = sender.input_sender().clone();
        widgets
            .left_bar_container
            .connect_local("resized", false, move |values| {
                let width = values[1].get::<i32>().expect("width i32");
                let _ = left_sender.send(FrameSpacerInput::WidthUpdated(width));
                let _ = frame_sender.send(FrameInput::BarWidthChanged(Edge::Left, width));
                None
            });

        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.right_bar_and_menu_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                frame_widget.update_style(|s| s.right_thickness = width as f64);
                None
            },
        );
        let right_sender = self.right_spacer.sender().clone();
        let frame_sender = sender.input_sender().clone();
        widgets
            .right_bar_container
            .connect_local("resized", false, move |values| {
                let width = values[1].get::<i32>().expect("width i32");
                let _ = right_sender.send(FrameSpacerInput::WidthUpdated(width));
                let _ = frame_sender.send(FrameInput::BarWidthChanged(Edge::Right, width));
                None
            });

        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.top_left_expander.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget.update_style(|s| s.left_top_expander_height = height as f64);
                None
            },
        );
        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.top_right_expander.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget.update_style(|s| s.right_top_expander_height = height as f64);
                None
            },
        );
        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.bottom_left_expander.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget.update_style(|s| s.left_bottom_expander_height = height as f64);
                None
            },
        );
        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.bottom_right_expander.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget.update_style(|s| s.right_bottom_expander_height = height as f64);
                None
            },
        );
        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.left_revealer_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                frame_widget.update_style(|s| s.left_expander_width = width as f64);
                None
            },
        );
        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.right_revealer_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                frame_widget.update_style(|s| s.right_expander_width = width as f64);
                None
            },
        );

        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.top_revealer_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget.update_style(|s| s.top_revealer_size = (width as f64, height as f64));
                None
            },
        );

        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.top_left_revealer_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget
                    .update_style(|s| s.top_left_revealer_size = (width as f64, height as f64));
                None
            },
        );

        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.top_right_revealer_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget
                    .update_style(|s| s.top_right_revealer_size = (width as f64, height as f64));
                None
            },
        );

        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.bottom_revealer_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget
                    .update_style(|s| s.bottom_revealer_size = (width as f64, height as f64));
                None
            },
        );

        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.bottom_left_revealer_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget
                    .update_style(|s| s.bottom_left_revealer_size = (width as f64, height as f64));
                None
            },
        );

        let frame_widget = widgets.frame_draw_widget.clone();
        widgets.bottom_right_revealer_container.connect_local(
            "resized",
            false,
            move |values: &[glib::Value]| {
                let width = values[1].get::<i32>().expect("width i32");
                let height = values[2].get::<i32>().expect("height i32");
                frame_widget
                    .update_style(|s| s.bottom_right_revealer_size = (width as f64, height as f64));
                None
            },
        );
    }

    fn apply_left_and_right_side_children(&self, widgets: &FrameWidgets, positions: MenuPositions) {
        widgets.left_stack.remove_all();
        widgets.right_stack.remove_all();
        widgets.top_stack.remove_all();
        widgets.top_left_stack.remove_all();
        widgets.top_right_stack.remove_all();
        widgets.bottom_stack.remove_all();
        widgets.bottom_left_stack.remove_all();
        widgets.bottom_right_stack.remove_all();

        for (name, menu) in self.named_menus() {
            let position = match name {
                CLOCK_MENU => positions.clock.clone(),
                CLIPBOARD_MENU => positions.clipboard.clone(),
                QUICK_SETTINGS_MENU => positions.quick_settings.clone(),
                NOTIFICATION_MENU => positions.notification.clone(),
                SCREENSHOT_MENU => positions.screenshot.clone(),
                APP_LAUNCHER_MENU => positions.app_launcher.clone(),
                WALLPAPER_MENU => positions.wallpaper.clone(),
                NETWORK_MENU => positions.network.clone(),
                BLUETOOTH_MENU => positions.bluetooth.clone(),
                AUDIO_OUTPUT_MENU => positions.audio_output.clone(),
                AUDIO_INPUT_MENU => positions.audio_input.clone(),
                BATTERY_MENU => positions.battery.clone(),
                SYSTEM_INFO_MENU => positions.system_info.clone(),
                MEDIA_MENU => positions.media.clone(),
                _ => positions.screenshare.clone(),
            };
            let widget: Widget = menu.widget().clone().upcast();
            Self::add_to_stack(widgets, &widget, name, &position);
        }
    }

    fn add_to_stack(widgets: &FrameWidgets, widget: &Widget, name: &str, position: &Position) {
        match position {
            Position::Top => {
                widgets.top_stack.add_named(widget, Some(name));
            }
            Position::Bottom => {
                widgets.bottom_stack.add_named(widget, Some(name));
            }
            Position::Left => {
                widgets.left_stack.add_named(widget, Some(name));
            }
            Position::Right => {
                widgets.right_stack.add_named(widget, Some(name));
            }
            Position::TopLeft => {
                widgets.top_left_stack.add_named(widget, Some(name));
            }
            Position::TopRight => {
                widgets.top_right_stack.add_named(widget, Some(name));
            }
            Position::BottomLeft => {
                widgets.bottom_left_stack.add_named(widget, Some(name));
            }
            Position::BottomRight => {
                widgets.bottom_right_stack.add_named(widget, Some(name));
            }
        }
    }

    fn build_bar(
        sender: &ComponentSender<Self>,
        bar_type: BarType,
        monitor: gdk::Monitor,
    ) -> Controller<BarModel> {
        let edge = match bar_type {
            BarType::Top => Edge::Top,
            BarType::Bottom => Edge::Bottom,
            BarType::Left => Edge::Left,
            BarType::Right => Edge::Right,
        };
        BarModel::builder()
            .launch(BarInit { bar_type, monitor })
            .forward(sender.input_sender(), move |msg| match msg {
                BarOutput::ClockClicked => FrameInput::ToggleClockMenu,
                BarOutput::ClipboardClicked => FrameInput::ToggleClipboardMenu,
                BarOutput::MainMenuClicked => FrameInput::ToggleQuickSettingsMenu,
                BarOutput::NotificationsClicked => FrameInput::ToggleNotificationMenu,
                BarOutput::ScreenshotClicked => FrameInput::ToggleScreenshotMenu,
                BarOutput::AppLauncherClicked => FrameInput::ToggleAppLauncherMenu,
                BarOutput::WallpaperClicked => FrameInput::ToggleWallpaperMenu,
                BarOutput::NetworkClicked => FrameInput::ToggleNetworkMenu,
                BarOutput::BluetoothClicked => FrameInput::ToggleBluetoothMenu,
                BarOutput::AudioOutputClicked => FrameInput::ToggleAudioOutputMenu,
                BarOutput::AudioInputClicked => FrameInput::ToggleAudioInputMenu,
                BarOutput::BatteryClicked => FrameInput::ToggleBatteryMenu,
                BarOutput::SystemInfoClicked => FrameInput::ToggleSystemInfoMenu,
                BarOutput::MediaClicked => FrameInput::ToggleMediaMenu,
                BarOutput::CloseMenu => FrameInput::CloseMenus,
                BarOutput::VisibilityChanged(visible) => {
                    FrameInput::BarVisibilityChanged(edge, visible)
                }
                BarOutput::SectionsChanged { split, open_gaps } => FrameInput::BarSectionsChanged {
                    edge,
                    split,
                    open_gaps,
                },
            })
    }

    fn build_menu(sender: &ComponentSender<Self>, menu_type: MenuType) -> Controller<MenuModel> {
        MenuModel::builder()
            .launch(MenuInit { menu_type })
            .forward(sender.input_sender(), |msg| match msg {
                MenuOutput::CloseMenu => FrameInput::CloseMenus,
            })
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        self.top_spacer.widget().destroy();
        self.bottom_spacer.widget().destroy();
        self.left_spacer.widget().destroy();
        self.right_spacer.widget().destroy();
    }
}
