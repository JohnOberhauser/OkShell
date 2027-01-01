mod animation;
mod menu;
mod widgets;

pub use animation::*;
pub use menu::*;
pub use widgets::*;

use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::{Orientation, Position};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Menus {
    pub clock_menu: Menu,
    pub clipboard_menu: Menu,
    pub quick_settings_menu: Menu,
    pub notification_menu: Menu,
    pub screenshot_menu: Menu,
    pub app_launcher_menu: Menu,
    pub wallpaper_menu: Menu,
    pub network_menu: Menu,
    pub bluetooth_menu: Menu,
    pub audio_output_menu: Menu,
    pub audio_input_menu: Menu,
    pub battery_menu: Menu,
    pub system_info_menu: Menu,
    pub media_menu: Menu,
    pub screenshare_menu: ScreenshareMenu,
    pub left_menu_expansion_type: VerticalMenuExpansion,
    pub right_menu_expansion_type: VerticalMenuExpansion,
    pub animation: MenuAnimation,
}

impl Default for Menus {
    fn default() -> Self {
        Self {
            clock_menu: Menu {
                position: Position::Left,
                widgets: vec![
                    MenuWidget::Date,
                    MenuWidget::Calendar,
                    MenuWidget::ClockTools(ClockToolsConfig::default()),
                    MenuWidget::Weather,
                    MenuWidget::WeatherHourlyGraph,
                    MenuWidget::WeatherDailyGraph,
                ],
                minimum_width: 410,
                spacing: 20,
            },
            clipboard_menu: Menu {
                position: Position::Left,
                widgets: vec![MenuWidget::Clipboard(ClipboardMenuWidgetConfig::default())],
                minimum_width: 410,
                spacing: 20,
            },
            quick_settings_menu: Menu {
                position: Position::TopLeft,
                widgets: vec![
                    MenuWidget::Clock,
                    MenuWidget::User,
                    MenuWidget::Container(ContainerConfig {
                        widgets: vec![
                            MenuWidget::Network(NetworkMenuWidgetConfig::default()),
                            MenuWidget::Bluetooth(BluetoothMenuWidgetConfig::default()),
                            MenuWidget::AudioOutput(AudioOutputMenuWidgetConfig::default()),
                            MenuWidget::AudioInput(AudioInputMenuWidgetConfig::default()),
                            MenuWidget::Brightness,
                            MenuWidget::PowerProfiles(PowerProfilesMenuWidgetConfig::default()),
                        ],
                        spacing: 10,
                        orientation: Orientation::Vertical,
                        minimum_width: 0,
                    }),
                    MenuWidget::MediaPlayer,
                    MenuWidget::QuickActions(QuickActionsConfig {
                        widgets: vec![
                            QuickActionWidget::AirplaneMode,
                            QuickActionWidget::Nightlight,
                            QuickActionWidget::HyprPicker,
                            QuickActionWidget::Settings,
                        ],
                    }),
                    MenuWidget::QuickActions(QuickActionsConfig {
                        widgets: vec![
                            QuickActionWidget::Logout,
                            QuickActionWidget::Lock,
                            QuickActionWidget::Reboot,
                            QuickActionWidget::Shutdown,
                        ],
                    }),
                ],
                minimum_width: 410,
                spacing: 20,
            },
            notification_menu: Menu {
                position: Position::Left,
                widgets: vec![MenuWidget::Notifications(
                    NotificationsMenuWidgetConfig::default(),
                )],
                minimum_width: 410,
                spacing: 20,
            },
            screenshot_menu: Menu {
                position: Position::BottomLeft,
                widgets: vec![MenuWidget::Screenshots, MenuWidget::ScreenRecording],
                minimum_width: 410,
                spacing: 20,
            },
            app_launcher_menu: Menu {
                position: Position::Left,
                widgets: vec![MenuWidget::AppLauncher(
                    AppLauncherMenuWidgetConfig::default(),
                )],
                minimum_width: 410,
                spacing: 20,
            },
            wallpaper_menu: Menu {
                position: Position::Bottom,
                widgets: vec![
                    MenuWidget::ThemePicker(ThemePickerMenuWidgetConfig::default()),
                    MenuWidget::Wallpaper(WallpaperMenuWidgetConfig::default()),
                ],
                minimum_width: 1200,
                spacing: 20,
            },
            network_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Network(NetworkMenuWidgetConfig {
                    always_expanded: true,
                })],
                minimum_width: 410,
                spacing: 20,
            },
            bluetooth_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Bluetooth(BluetoothMenuWidgetConfig {
                    always_expanded: true,
                })],
                minimum_width: 410,
                spacing: 20,
            },
            audio_output_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::AudioOutput(AudioOutputMenuWidgetConfig {
                    always_expanded: true,
                })],
                minimum_width: 410,
                spacing: 20,
            },
            audio_input_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::AudioInput(AudioInputMenuWidgetConfig {
                    always_expanded: true,
                })],
                minimum_width: 410,
                spacing: 20,
            },
            battery_menu: Menu {
                position: Position::TopRight,
                widgets: vec![
                    MenuWidget::Battery,
                    MenuWidget::PowerProfiles(PowerProfilesMenuWidgetConfig {
                        always_expanded: true,
                    }),
                ],
                minimum_width: 410,
                spacing: 20,
            },
            system_info_menu: Menu {
                position: Position::Right,
                widgets: vec![
                    MenuWidget::Processes(ProcessesMenuWidgetConfig::default()),
                    MenuWidget::Container(ContainerConfig {
                        widgets: vec![
                            MenuWidget::Container(ContainerConfig {
                                widgets: vec![
                                    MenuWidget::CpuUsage(UsageMenuWidgetConfig::default()),
                                    MenuWidget::GpuUsage(UsageMenuWidgetConfig::default()),
                                ],
                                spacing: 20,
                                orientation: Orientation::Vertical,
                                minimum_width: 410,
                            }),
                            MenuWidget::Container(ContainerConfig {
                                widgets: vec![
                                    MenuWidget::MemoryUsage(UsageMenuWidgetConfig::default()),
                                    MenuWidget::NetworkUsage(
                                        NetworkUsageMenuWidgetConfig::default(),
                                    ),
                                ],
                                spacing: 20,
                                orientation: Orientation::Vertical,
                                minimum_width: 410,
                            }),
                        ],
                        spacing: 20,
                        orientation: Orientation::Horizontal,
                        minimum_width: 0,
                    }),
                    MenuWidget::DiskUsage,
                ],
                minimum_width: 410,
                spacing: 20,
            },
            media_menu: Menu {
                position: Position::BottomRight,
                widgets: vec![MenuWidget::MediaPlayer],
                minimum_width: 410,
                spacing: 20,
            },
            screenshare_menu: ScreenshareMenu {
                position: Position::Left,
            },
            left_menu_expansion_type: VerticalMenuExpansion::AlwaysExpanded,
            right_menu_expansion_type: VerticalMenuExpansion::AlwaysExpanded,
            animation: MenuAnimation::default(),
        }
    }
}
