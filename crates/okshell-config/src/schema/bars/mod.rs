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
                top_widgets: vec![
                    BarWidget::QuickSettings(QuickSettingsConfig::default()),
                    BarWidget::CpuUsage,
                    BarWidget::MemoryUsage,
                    BarWidget::DiskUsage,
                    BarWidget::HyprlandWorkspaces(HyprlandWorkspacesConfig::default()),
                ],
                center_widgets: vec![BarWidget::HyprlandDock],
                bottom_widgets: vec![
                    BarWidget::RecordingIndicator,
                    BarWidget::Tray,
                    BarWidget::Screenshot,
                    BarWidget::Wallpaper,
                    BarWidget::Clipboard,
                    BarWidget::Notifications(NotificationsConfig::default()),
                    BarWidget::AudioInput,
                    BarWidget::AudioOutput,
                    BarWidget::Bluetooth,
                    BarWidget::Network,
                    BarWidget::Battery,
                    BarWidget::Clock,
                ],
            },
            right_bar: VerticalBar::default(),
        }
    }
}
