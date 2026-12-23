use crate::menus::builder::build_widget;
use crate::menus::menu_widgets::screenshare::screenshare_menu_widget::{
    ScreenshareMenuWidgetInit, ScreenshareMenuWidgetInput, ScreenshareMenuWidgetModel,
    ScreenshareMenuWidgetOutput,
};
use crate::menus::reveal::notify_reveal;
use okshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::schema::bars::{BarsStoreFields, FrameStoreFields};
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::menus::{MenuStoreFields, MenuWidget, MenusStoreFields};
use okshell_utils::clear_box::clear_box;
use reactive_graph::traits::Get;
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, RelmWidgetExt,
    gtk, gtk::prelude::*,
};
use std::fmt::Debug;

pub(crate) enum MenuType {
    Clipboard,
    Clock,
    Notifications,
    QuickSettings,
    Screenshot,
    AppLauncher,
    Wallpaper,
    Network,
    Bluetooth,
    AudioOutput,
    AudioInput,
    Battery,
    SystemInfo,
    Media,
    HyprlandScreenshare,
}

/// Which bars are showing on this monitor, so a menu knows whether each of its sides faces a
/// bar (inner gap) or the screen edge (outer gap).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct BarVisibility {
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
}

pub(crate) struct MenuModel {
    widget_controllers: Vec<Box<dyn GenericWidgetController>>,
    minimum_width: i32,
    spacing: i32,
    css_class: String,
    /// The frame isn't drawn, so the menu floats with gaps around it.
    floating: bool,
    outer_gap: i32,
    inner_gap: i32,
    bar_visibility: BarVisibility,
    /// Whether the menu is open, so rebuilt widgets can be told.
    revealed: bool,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum MenuInput {
    RevealChanged(bool),
    SetWidget(Vec<MenuWidget>),
    SetMinimumWidth(i32),
    SetSpacing(i32),
    SetFloating(bool),
    SetOuterGap(i32),
    SetInnerGap(i32),
    SetBarVisibility(BarVisibility),
    AddHyprlandScreenshareWidget,
    ForwardHyprlandScreenshareReply(tokio::sync::oneshot::Sender<String>, String),
}

#[derive(Debug)]
pub(crate) enum MenuOutput {
    CloseMenu,
}

pub(crate) struct MenuInit {
    pub(crate) menu_type: MenuType,
}

#[relm4::component(pub)]
impl Component for MenuModel {
    type CommandOutput = ();
    type Input = MenuInput;
    type Output = MenuOutput;
    type Init = MenuInit;

    view! {
        #[root]
        #[name = "scrolled_window"]
        gtk::ScrolledWindow {
            set_css_classes: &["menu-scroll-window", model.css_class.as_str()],
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_propagate_natural_height: true,
            #[watch]
            set_width_request: model.minimum_width,
            set_propagate_natural_width: false,
            #[watch]
            set_margin_top: model.margin(model.bar_visibility.top),
            #[watch]
            set_margin_bottom: model.margin(model.bar_visibility.bottom),
            #[watch]
            set_margin_start: model.margin(model.bar_visibility.left),
            #[watch]
            set_margin_end: model.margin(model.bar_visibility.right),

            #[name = "widget_container"]
            gtk::Box {
                set_margin_all: 20,
                #[watch]
                set_spacing: model.spacing,
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: false,
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let base_config = okshell_config::config_manager::config_manager().config();

        let mut effects = EffectScope::new();

        let css_class: String;

        match params.menu_type {
            MenuType::Clock => {
                css_class = "clock-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().clock_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().clock_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().clock_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::Clipboard => {
                css_class = "clipboard-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().clipboard_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().clipboard_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().clipboard_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::QuickSettings => {
                css_class = "quick-settings-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().quick_settings_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().quick_settings_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().quick_settings_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::Notifications => {
                css_class = "notifications-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().notification_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().notification_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().notification_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::Screenshot => {
                css_class = "screenshot-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().screenshot_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().screenshot_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().screenshot_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::AppLauncher => {
                css_class = "app-launcher-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().app_launcher_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().app_launcher_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().app_launcher_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::Wallpaper => {
                css_class = "wallpaper-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().wallpaper_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().wallpaper_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().wallpaper_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::Network => {
                css_class = "network-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().network_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().network_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().network_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::Bluetooth => {
                css_class = "bluetooth-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().bluetooth_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().bluetooth_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().bluetooth_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::AudioOutput => {
                css_class = "audio-output-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().audio_output_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().audio_output_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().audio_output_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::AudioInput => {
                css_class = "audio-input-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().audio_input_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().audio_input_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().audio_input_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::Battery => {
                css_class = "battery-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().battery_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().battery_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().battery_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::SystemInfo => {
                css_class = "system-info-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().system_info_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().system_info_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().system_info_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::Media => {
                css_class = "media-menu".to_string();
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let widgets = config.menus().media_menu().widgets().get();
                    sender_clone.input(MenuInput::SetWidget(widgets));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let minimum_width = config.menus().media_menu().minimum_width().get();
                    sender_clone.input(MenuInput::SetMinimumWidth(minimum_width));
                });
                let config = base_config.clone();
                let sender_clone = sender.clone();
                effects.push(move |_| {
                    let config = config.clone();
                    let spacing = config.menus().media_menu().spacing().get();
                    sender_clone.input(MenuInput::SetSpacing(spacing));
                });
            }
            MenuType::HyprlandScreenshare => {
                css_class = "hyprland-screenshare-menu".to_string();
                sender.input(MenuInput::AddHyprlandScreenshareWidget);
            }
        }

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let draw_frame = okshell_config::config_manager::config_manager()
                .config()
                .bars()
                .frame()
                .enable_frame()
                .get();
            sender_clone.input(MenuInput::SetFloating(!draw_frame));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let gap = okshell_config::config_manager::config_manager()
                .config()
                .bars()
                .frame()
                .outer_gap()
                .get();
            sender_clone.input(MenuInput::SetOuterGap(gap));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let gap = okshell_config::config_manager::config_manager()
                .config()
                .bars()
                .frame()
                .inner_gap()
                .get();
            sender_clone.input(MenuInput::SetInnerGap(gap));
        });

        let model = MenuModel {
            widget_controllers: Vec::new(),
            minimum_width: 410,
            spacing: 20,
            css_class,
            floating: false,
            outer_gap: 0,
            inner_gap: 0,
            bar_visibility: BarVisibility::default(),
            revealed: false,
            _effects: effects,
        };

        let widgets = view_output!();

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
            MenuInput::RevealChanged(visible) => {
                self.revealed = visible;
                // Let widgets that care (including ones inside containers) know.
                notify_reveal(&self.widget_controllers, visible);
            }
            MenuInput::SetWidget(menu_widgets) => {
                clear_box(&widgets.widget_container);
                self.widget_controllers.clear();
                for item in menu_widgets {
                    let controller = build_widget(&item, gtk::Orientation::Vertical, &sender);
                    widgets.widget_container.append(&controller.root_widget());
                    self.widget_controllers.push(controller);
                }
                // A config change rebuilt the widgets while the menu may be
                // open. New widgets assume it's closed, so tell them.
                if self.revealed {
                    notify_reveal(&self.widget_controllers, true);
                }
            }
            MenuInput::SetMinimumWidth(width) => {
                self.minimum_width = width;
            }
            MenuInput::SetSpacing(spacing) => {
                self.spacing = spacing.max(0);
            }
            MenuInput::SetFloating(floating) => {
                self.floating = floating;
            }
            MenuInput::SetOuterGap(gap) => {
                self.outer_gap = gap.max(0);
            }
            MenuInput::SetInnerGap(gap) => {
                self.inner_gap = gap.max(0);
            }
            MenuInput::SetBarVisibility(visibility) => {
                self.bar_visibility = visibility;
            }
            MenuInput::AddHyprlandScreenshareWidget => {
                let controller = Box::new(
                    ScreenshareMenuWidgetModel::builder()
                        .launch(ScreenshareMenuWidgetInit {})
                        .forward(sender.output_sender(), |msg| match msg {
                            ScreenshareMenuWidgetOutput::CloseMenu => MenuOutput::CloseMenu,
                        }),
                );
                widgets.widget_container.append(&controller.root_widget());
                self.widget_controllers.push(controller);
            }
            MenuInput::ForwardHyprlandScreenshareReply(reply, payload) => {
                if let Some(first_controller) = self.widget_controllers.first()
                    && let Some(controller) =
                        first_controller.downcast_ref::<Controller<ScreenshareMenuWidgetModel>>()
                {
                    controller
                        .sender()
                        .send(ScreenshareMenuWidgetInput::SetReply(reply, payload))
                        .ok();
                }
            }
        }
        self.update_view(widgets, sender);
    }
}

impl MenuModel {
    /// A side facing a visible bar gets the inner gap; a side facing the screen edge gets the
    /// outer gap, matching the bars' own distance from the edge.
    fn margin(&self, bar_visible: bool) -> i32 {
        match (self.floating, bar_visible) {
            (false, _) => 0,
            (true, true) => self.inner_gap,
            (true, false) => self.outer_gap,
        }
    }
}

impl Debug for MenuModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuModel").finish()
    }
}
