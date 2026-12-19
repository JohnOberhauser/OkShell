mod container;
mod quick_actions;
mod spacer;

pub use container::*;
pub use quick_actions::*;
pub use spacer::*;

use reactive_stores::Store;
use schemars::JsonSchema;
use serde::Serialize;

use crate::schema::common::{impl_patch_field, widget_enum};

widget_enum! {
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Store, JsonSchema)]
    pub enum MenuWidget {
        AppLauncher => "App Launcher",
        AudioInput => "Audio Input",
        AudioOutput => "Audio Output",
        Bluetooth => "Bluetooth",
        Calendar => "Calendar",
        Clipboard => "Clipboard",
        Clock => "Clock",
        Container(ContainerConfig) => "Container",
        CpuUsage => "CPU Usage",
        DiskUsage => "Disk Usage",
        Divider => "Divider",
        MediaPlayer => "Media Player",
        MemoryUsage => "Memory Usage",
        Network => "Network",
        Notifications => "Notifications",
        PowerProfiles => "Power Profiles",
        QuickActions(QuickActionsConfig) => "Quick Actions",
        Screenshots => "Screenshots",
        ScreenRecording => "Screen Recording",
        Spacer(SpacerConfig) => "Spacer",
        ThemePicker => "Theme Picker",
        Wallpaper => "Wallpaper",
        Weather => "Weather",
        WeatherDailyGraph => "Weather Daily Graph",
        WeatherHourlyGraph => "Weather Hourly Graph",
    }
}

impl_patch_field!(MenuWidget);

impl MenuWidget {
    pub fn action_name(&self) -> String {
        self.display_name().to_lowercase().replace(' ', "-")
    }
}
