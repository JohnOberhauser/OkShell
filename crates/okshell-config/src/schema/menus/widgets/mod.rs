mod audio_input;
mod audio_output;
mod bluetooth;
mod clock_tools;
mod container;
mod lists;
mod network;
mod power_profiles;
mod quick_actions;
mod spacer;
mod usage;

pub use audio_input::*;
pub use audio_output::*;
pub use bluetooth::*;
pub use clock_tools::*;
pub use container::*;
pub use lists::*;
pub use network::*;
pub use power_profiles::*;
pub use quick_actions::*;
pub use spacer::*;
pub use usage::*;

use reactive_stores::Store;
use schemars::JsonSchema;
use serde::Serialize;

use crate::schema::common::{impl_patch_field, widget_enum};

widget_enum! {
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Store, JsonSchema)]
    pub enum MenuWidget {
        AppLauncher(AppLauncherMenuWidgetConfig) => "menu-widget-app-launcher",
        AudioInput(AudioInputMenuWidgetConfig) => "menu-widget-audio-input",
        AudioOutput(AudioOutputMenuWidgetConfig) => "menu-widget-audio-output",
        Battery => "menu-widget-battery",
        Bluetooth(BluetoothMenuWidgetConfig) => "menu-widget-bluetooth",
        Brightness => "menu-widget-brightness",
        Calendar => "menu-widget-calendar",
        Clipboard(ClipboardMenuWidgetConfig) => "menu-widget-clipboard",
        Clock => "menu-widget-clock",
        ClockTools(ClockToolsConfig) => "menu-widget-clock-tools",
        Container(ContainerConfig) => "menu-widget-container",
        CpuUsage(UsageMenuWidgetConfig) => "menu-widget-cpu-usage",
        Date => "menu-widget-date",
        DiskUsage => "menu-widget-disk-usage",
        Divider => "menu-widget-divider",
        GpuUsage(UsageMenuWidgetConfig) => "menu-widget-gpu-usage",
        MediaPlayer => "menu-widget-media-player",
        MemoryUsage(UsageMenuWidgetConfig) => "menu-widget-memory-usage",
        Network(NetworkMenuWidgetConfig) => "menu-widget-network",
        NetworkUsage(NetworkUsageMenuWidgetConfig) => "menu-widget-network-usage",
        Notifications(NotificationsMenuWidgetConfig) => "menu-widget-notifications",
        PowerProfiles(PowerProfilesMenuWidgetConfig) => "menu-widget-power-profiles",
        Processes(ProcessesMenuWidgetConfig) => "menu-widget-processes",
        QuickActions(QuickActionsConfig) => "menu-widget-quick-actions",
        Screenshots => "menu-widget-screenshots",
        ScreenRecording => "menu-widget-screen-recording",
        Spacer(SpacerConfig) => "menu-widget-spacer",
        ThemePicker(ThemePickerMenuWidgetConfig) => "menu-widget-theme-picker",
        User => "menu-widget-user",
        Wallpaper(WallpaperMenuWidgetConfig) => "menu-widget-wallpaper",
        Weather => "menu-widget-weather",
        WeatherDailyGraph => "menu-widget-weather-daily-graph",
        WeatherHourlyGraph => "menu-widget-weather-hourly-graph",
    }
}

impl_patch_field!(MenuWidget);

impl MenuWidget {
    /// A GIO action name for this widget. Built from the variant name rather
    /// than the display name, which is translated and may not be ASCII.
    pub fn action_name(&self) -> String {
        self.variant_name().to_lowercase()
    }
}
