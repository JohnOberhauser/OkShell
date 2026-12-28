mod bar;
mod frame;
mod widgets;

pub use bar::*;
pub use frame::*;
pub use widgets::*;

use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Bars {
    pub frame: Frame,
    pub top_bar: HorizontalBar,
    pub bottom_bar: HorizontalBar,
    pub left_bar: VerticalBar,
    pub right_bar: VerticalBar,
}

impl Default for Bars {
    fn default() -> Self {
        Self {
            frame: Frame::default(),
            top_bar: HorizontalBar::default(),
            bottom_bar: HorizontalBar::default(),
            left_bar: VerticalBar {
                minimum_width: 58,
                reveal_by_default: true,
                style: BarStyle::default(),
                top_widgets: vec![
                    BarWidget::QuickSettings(QuickSettingsConfig::default()),
                    BarWidget::Workspaces(WorkspacesConfig::default()),
                ],
                center_widgets: vec![BarWidget::Dock],
                bottom_widgets: vec![
                    BarWidget::Screenshot,
                    BarWidget::Wallpaper,
                    BarWidget::Clipboard,
                    BarWidget::Notifications(NotificationsConfig::default()),
                    BarWidget::Clock,
                ],
            },
            right_bar: VerticalBar {
                minimum_width: 58,
                reveal_by_default: true,
                style: BarStyle::default(),
                top_widgets: vec![
                    BarWidget::Battery,
                    BarWidget::Network(ClickActions::default()),
                    BarWidget::VpnIndicator,
                    BarWidget::Bluetooth(ClickActions::default()),
                    BarWidget::AudioInput(ClickActions::default()),
                    BarWidget::AudioOutput(ClickActions::default()),
                    BarWidget::NightLight,
                    BarWidget::LayoutSwitcher,
                    BarWidget::RemovableDisks,
                    BarWidget::Tray(TrayConfig::default()),
                    BarWidget::Privacy(PrivacyConfig::default()),
                    BarWidget::RecordingIndicator,
                ],
                center_widgets: vec![
                    BarWidget::CpuUsage(ClickActions::default()),
                    BarWidget::MemoryUsage(ClickActions::default()),
                    BarWidget::GpuUsage(ClickActions::default()),
                    BarWidget::DiskUsage(ClickActions::default()),
                    BarWidget::NetworkUsage(NetworkUsageBarConfig::default()),
                ],
                bottom_widgets: vec![
                    BarWidget::AudioVisualizer(CavaConfig::default()),
                    BarWidget::MediaInfo(MediaInfoConfig::default()),
                    BarWidget::MediaControls(MediaControlsConfig::default()),
                ],
            },
        }
    }
}
