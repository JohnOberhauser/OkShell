mod animation;
mod menu;
mod widgets;

pub use animation::*;
pub use menu::*;
pub use widgets::*;

use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::bars::NetworkUsageConfig;
use crate::schema::common::Position;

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
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::Calendar,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::ClockTools(ClockToolsConfig::default()),
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::Weather,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::WeatherHourlyGraph,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::WeatherDailyGraph,
                ],
                minimum_width: 410,
            },
            clipboard_menu: Menu {
                position: Position::Left,
                widgets: vec![MenuWidget::Clipboard],
                minimum_width: 410,
            },
            quick_settings_menu: Menu {
                position: Position::Left,
                widgets: vec![
                    MenuWidget::Clock,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::User,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::Network(NetworkMenuWidgetConfig::default()),
                    MenuWidget::Bluetooth(BluetoothMenuWidgetConfig::default()),
                    MenuWidget::AudioOutput(AudioOutputMenuWidgetConfig::default()),
                    MenuWidget::AudioInput(AudioInputMenuWidgetConfig::default()),
                    MenuWidget::PowerProfiles(PowerProfilesMenuWidgetConfig::default()),
                    MenuWidget::MediaPlayer,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::QuickActions(QuickActionsConfig {
                        widgets: vec![
                            QuickActionWidget::AirplaneMode,
                            QuickActionWidget::Nightlight,
                            QuickActionWidget::HyprPicker,
                            QuickActionWidget::Settings,
                        ],
                    }),
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::QuickActions(QuickActionsConfig {
                        widgets: vec![
                            QuickActionWidget::Logout,
                            QuickActionWidget::Lock,
                            QuickActionWidget::Reboot,
                            QuickActionWidget::Shutdown,
                        ],
                    }),
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::CpuUsage,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::MemoryUsage,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::DiskUsage,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::NetworkUsage(NetworkUsageConfig::default()),
                ],
                minimum_width: 410,
            },
            notification_menu: Menu {
                position: Position::Left,
                widgets: vec![MenuWidget::Notifications],
                minimum_width: 410,
            },
            screenshot_menu: Menu {
                position: Position::Left,
                widgets: vec![
                    MenuWidget::Screenshots,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::ScreenRecording,
                ],
                minimum_width: 410,
            },
            app_launcher_menu: Menu {
                position: Position::Left,
                widgets: vec![MenuWidget::AppLauncher],
                minimum_width: 410,
            },
            wallpaper_menu: Menu {
                position: Position::Bottom,
                widgets: vec![
                    MenuWidget::ThemePicker,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::Wallpaper,
                ],
                minimum_width: 1200,
            },
            network_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Network(NetworkMenuWidgetConfig {
                    always_expanded: true,
                })],
                minimum_width: 410,
            },
            bluetooth_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::Bluetooth(BluetoothMenuWidgetConfig {
                    always_expanded: true,
                })],
                minimum_width: 410,
            },
            audio_output_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::AudioOutput(AudioOutputMenuWidgetConfig {
                    always_expanded: true,
                })],
                minimum_width: 410,
            },
            audio_input_menu: Menu {
                position: Position::TopRight,
                widgets: vec![MenuWidget::AudioInput(AudioInputMenuWidgetConfig {
                    always_expanded: true,
                })],
                minimum_width: 410,
            },
            battery_menu: Menu {
                position: Position::TopRight,
                widgets: vec![
                    MenuWidget::Battery,
                    MenuWidget::Spacer(SpacerConfig { size: 20 }),
                    MenuWidget::PowerProfiles(PowerProfilesMenuWidgetConfig {
                        always_expanded: true,
                    }),
                ],
                minimum_width: 410,
            },
            media_menu: Menu {
                position: Position::BottomRight,
                widgets: vec![MenuWidget::MediaPlayer],
                minimum_width: 410,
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
