//! Settings for a single menu. All menus share this component; `MenuKind`
//! picks which part of the config it reads and writes.

use crate::menu_settings::menu_widget_list::{
    MenuWidgetListInit, MenuWidgetListInput, MenuWidgetListModel, MenuWidgetListOutput,
};
use crate::settings_navigator::SettingsNavigator;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::common::Position;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::menus::{
    Menu, MenuStoreFields, MenuWidget, Menus, MenusStoreFields, ScreenshareMenuStoreFields,
};
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MenuKind {
    QuickSettings,
    Clock,
    Clipboard,
    Screenshot,
    Notifications,
    AppLauncher,
    Wallpaper,
    Network,
    Bluetooth,
    AudioOutput,
    AudioInput,
    Battery,
    SystemInfo,
    Media,
    Screenshare,
}

impl MenuKind {
    pub fn title(self) -> String {
        match self {
            MenuKind::QuickSettings => t!("menus-quick-settings"),
            MenuKind::Clock => t!("menus-clock"),
            MenuKind::Clipboard => t!("menus-clipboard"),
            MenuKind::Screenshot => t!("menus-screenshot"),
            MenuKind::Notifications => t!("menus-notifications"),
            MenuKind::AppLauncher => t!("menus-app-launcher"),
            MenuKind::Wallpaper => t!("menus-wallpaper"),
            MenuKind::Network => t!("menus-network"),
            MenuKind::Bluetooth => t!("menus-bluetooth"),
            MenuKind::AudioOutput => t!("menus-audio-output"),
            MenuKind::AudioInput => t!("menus-audio-input"),
            MenuKind::Battery => t!("menus-battery"),
            MenuKind::SystemInfo => t!("menus-system-info"),
            MenuKind::Media => t!("menus-media"),
            MenuKind::Screenshare => t!("menus-screen-share"),
        }
    }

    pub fn page_title(self) -> String {
        t!("menus-menu-page-title", menu = self.title())
    }

    /// The screen share menu has a fixed layout: only its position is configurable.
    pub fn has_widgets(self) -> bool {
        self != MenuKind::Screenshare
    }
}

// ── Config access ────────────────────────────────────────────────────────────

/// `.get()` inside effects (tracked), `.get_untracked()` for initial values.
macro_rules! read {
    ($field:expr, $tracked:expr) => {
        if $tracked {
            $field.get()
        } else {
            $field.get_untracked()
        }
    };
}

/// Runs `$body` with `$menu` bound to the store field of a widget-carrying menu.
macro_rules! with_menu {
    ($kind:expr, $menu:ident => $body:expr, screenshare => $fallback:expr) => {{
        let menus = config_manager().config().menus();
        match $kind {
            MenuKind::QuickSettings => {
                let $menu = menus.quick_settings_menu();
                $body
            }
            MenuKind::Clock => {
                let $menu = menus.clock_menu();
                $body
            }
            MenuKind::Clipboard => {
                let $menu = menus.clipboard_menu();
                $body
            }
            MenuKind::Screenshot => {
                let $menu = menus.screenshot_menu();
                $body
            }
            MenuKind::Notifications => {
                let $menu = menus.notification_menu();
                $body
            }
            MenuKind::AppLauncher => {
                let $menu = menus.app_launcher_menu();
                $body
            }
            MenuKind::Wallpaper => {
                let $menu = menus.wallpaper_menu();
                $body
            }
            MenuKind::Network => {
                let $menu = menus.network_menu();
                $body
            }
            MenuKind::Bluetooth => {
                let $menu = menus.bluetooth_menu();
                $body
            }
            MenuKind::AudioOutput => {
                let $menu = menus.audio_output_menu();
                $body
            }
            MenuKind::AudioInput => {
                let $menu = menus.audio_input_menu();
                $body
            }
            MenuKind::Battery => {
                let $menu = menus.battery_menu();
                $body
            }
            MenuKind::SystemInfo => {
                let $menu = menus.system_info_menu();
                $body
            }
            MenuKind::Media => {
                let $menu = menus.media_menu();
                $body
            }
            MenuKind::Screenshare => {
                let _ = menus;
                $fallback
            }
        }
    }};
}

fn read_position(kind: MenuKind, tracked: bool) -> Position {
    with_menu!(kind, menu => read!(menu.position(), tracked), screenshare => {
        let menu = config_manager().config().menus().screenshare_menu();
        read!(menu.position(), tracked)
    })
}

fn read_min_width(kind: MenuKind, tracked: bool) -> i32 {
    with_menu!(kind, menu => read!(menu.minimum_width(), tracked), screenshare => 0)
}

fn read_spacing(kind: MenuKind, tracked: bool) -> i32 {
    with_menu!(kind, menu => read!(menu.spacing(), tracked), screenshare => 0)
}

fn read_widgets(kind: MenuKind, tracked: bool) -> Vec<MenuWidget> {
    with_menu!(kind, menu => read!(menu.widgets(), tracked), screenshare => Vec::new())
}

fn menu_mut(menus: &mut Menus, kind: MenuKind) -> Option<&mut Menu> {
    match kind {
        MenuKind::QuickSettings => Some(&mut menus.quick_settings_menu),
        MenuKind::Clock => Some(&mut menus.clock_menu),
        MenuKind::Clipboard => Some(&mut menus.clipboard_menu),
        MenuKind::Screenshot => Some(&mut menus.screenshot_menu),
        MenuKind::Notifications => Some(&mut menus.notification_menu),
        MenuKind::AppLauncher => Some(&mut menus.app_launcher_menu),
        MenuKind::Wallpaper => Some(&mut menus.wallpaper_menu),
        MenuKind::Network => Some(&mut menus.network_menu),
        MenuKind::Bluetooth => Some(&mut menus.bluetooth_menu),
        MenuKind::AudioOutput => Some(&mut menus.audio_output_menu),
        MenuKind::AudioInput => Some(&mut menus.audio_input_menu),
        MenuKind::Battery => Some(&mut menus.battery_menu),
        MenuKind::SystemInfo => Some(&mut menus.system_info_menu),
        MenuKind::Media => Some(&mut menus.media_menu),
        MenuKind::Screenshare => None,
    }
}

fn write_position(kind: MenuKind, position: Position) {
    config_manager().update_config(move |config| {
        if kind == MenuKind::Screenshare {
            config.menus.screenshare_menu.position = position;
        } else if let Some(menu) = menu_mut(&mut config.menus, kind) {
            menu.position = position;
        }
    });
}

fn write_min_width(kind: MenuKind, width: i32) {
    config_manager().update_config(move |config| {
        if let Some(menu) = menu_mut(&mut config.menus, kind) {
            menu.minimum_width = width;
        }
    });
}

fn write_spacing(kind: MenuKind, spacing: i32) {
    config_manager().update_config(move |config| {
        if let Some(menu) = menu_mut(&mut config.menus, kind) {
            menu.spacing = spacing;
        }
    });
}

fn write_widgets(kind: MenuKind, widgets: Vec<MenuWidget>) {
    config_manager().update_config(move |config| {
        if let Some(menu) = menu_mut(&mut config.menus, kind) {
            menu.widgets = widgets;
        }
    });
}

// ── Component ────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub(crate) struct MenuPageModel {
    kind: MenuKind,
    position: Position,
    min_width: i32,
    spacing: i32,
    widget_list: Option<Controller<MenuWidgetListModel>>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum MenuPageInput {
    PositionChanged(Position),
    MinWidthChanged(i32),
    SpacingChanged(i32),
    WidgetsChanged(Vec<MenuWidget>),

    PositionEffect(Position),
    MinWidthEffect(i32),
    SpacingEffect(i32),
    WidgetsEffect(Vec<MenuWidget>),
}

pub(crate) struct MenuPageInit {
    pub kind: MenuKind,
    pub navigator: SettingsNavigator,
}

#[relm4::component(pub(crate))]
impl Component for MenuPageModel {
    type CommandOutput = ();
    type Input = MenuPageInput;
    type Output = ();
    type Init = MenuPageInit;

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
                    set_label: &t!("menus-layout-section"),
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
                                set_label: &t!("menus-position"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-position-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&Position::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(position_handler)]
                            set_selected: model.position.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(MenuPageInput::PositionChanged(Position::from_index(dd.selected())));
                            } @position_handler,
                        },
                    },

                    #[name = "min_width_row"]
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
                                set_label: &t!("menus-minimum-width"),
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
                            set_range: (0.0, 10000.0),
                            set_increments: (10.0, 50.0),
                            #[watch]
                            #[block_signal(min_width_handler)]
                            set_value: model.min_width as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(MenuPageInput::MinWidthChanged(s.value() as i32));
                            } @min_width_handler,
                        },
                    },

                    #[name = "spacing_row"]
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
                                set_label: &t!("menus-spacing"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-spacing-description"),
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
                            #[watch]
                            #[block_signal(spacing_handler)]
                            set_value: model.spacing as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(MenuPageInput::SpacingChanged(s.value() as i32));
                            } @spacing_handler,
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
        let kind = params.kind;
        let mut effects = EffectScope::new();

        let s = sender.clone();
        effects.push(move |_| {
            s.input(MenuPageInput::PositionEffect(read_position(kind, true)));
        });

        let widget_list = if kind.has_widgets() {
            let s = sender.clone();
            effects.push(move |_| {
                s.input(MenuPageInput::MinWidthEffect(read_min_width(kind, true)));
            });

            let s = sender.clone();
            effects.push(move |_| {
                s.input(MenuPageInput::SpacingEffect(read_spacing(kind, true)));
            });

            let s = sender.clone();
            effects.push(move |_| {
                s.input(MenuPageInput::WidgetsEffect(read_widgets(kind, true)));
            });

            Some(
                MenuWidgetListModel::builder()
                    .launch(MenuWidgetListInit {
                        title: t!("menus-widgets-section"),
                        context: kind.page_title(),
                        widgets: read_widgets(kind, false),
                        navigator: params.navigator,
                    })
                    .forward(sender.input_sender(), |msg| match msg {
                        MenuWidgetListOutput::Changed(widgets) => {
                            MenuPageInput::WidgetsChanged(widgets)
                        }
                    }),
            )
        } else {
            None
        };

        let model = MenuPageModel {
            kind,
            position: read_position(kind, false),
            min_width: read_min_width(kind, false),
            spacing: read_spacing(kind, false),
            widget_list,
            _effects: effects,
        };

        let widgets = view_output!();

        if let Some(list) = &model.widget_list {
            root.append(list.widget());
        } else {
            // Removed rather than hidden so the group's last-row styling stays right.
            for row in [&widgets.min_width_row, &widgets.spacing_row] {
                if let Some(group) = row.parent().and_downcast::<gtk::Box>() {
                    group.remove(row);
                }
            }
        }

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            MenuPageInput::PositionChanged(position) => {
                self.position = position.clone();
                write_position(self.kind, position);
            }
            MenuPageInput::MinWidthChanged(width) => {
                self.min_width = width;
                write_min_width(self.kind, width);
            }
            MenuPageInput::SpacingChanged(spacing) => {
                self.spacing = spacing;
                write_spacing(self.kind, spacing);
            }
            MenuPageInput::WidgetsChanged(widgets) => {
                write_widgets(self.kind, widgets);
            }
            MenuPageInput::PositionEffect(position) => {
                self.position = position;
            }
            MenuPageInput::MinWidthEffect(width) => {
                self.min_width = width;
            }
            MenuPageInput::SpacingEffect(spacing) => {
                self.spacing = spacing;
            }
            MenuPageInput::WidgetsEffect(widgets) => {
                if let Some(list) = &self.widget_list {
                    list.emit(MenuWidgetListInput::SetWidgetsEffect(widgets));
                }
            }
        }
    }
}
