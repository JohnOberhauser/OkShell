mod bar_toggle;
mod cava;
mod hyprland_workspaces;
mod network_usage;
mod notifications;
mod quick_settings;
mod tray;

pub use bar_toggle::*;
pub use cava::*;
pub use hyprland_workspaces::*;
pub use network_usage::*;
pub use notifications::*;
pub use quick_settings::*;
pub use tray::*;

use reactive_stores::Store;
use schemars::JsonSchema;
use serde::Serialize;

use crate::schema::common::{impl_patch_field, widget_enum};

widget_enum! {
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Store, JsonSchema)]
    pub enum BarWidget {
        AudioInput => "bar-widget-audio-input",
        AudioOutput => "bar-widget-audio-output",
        BarToggle(BarToggleConfig) => "bar-widget-bar-toggle",
        Battery => "bar-widget-battery",
        Bluetooth => "bar-widget-bluetooth",
        Cava(CavaConfig) => "bar-widget-cava",
        Clipboard => "bar-widget-clipboard",
        Clock => "bar-widget-clock",
        CpuUsage => "bar-widget-cpu-usage",
        DiskUsage => "bar-widget-disk-usage",
        HyprlandDock => "bar-widget-hyprland-dock",
        HyprlandLayoutSwitcher => "bar-widget-hyprland-layout-switcher",
        HyprlandWorkspaces(HyprlandWorkspacesConfig) => "bar-widget-hyprland-workspaces",
        HyprPicker => "bar-widget-hypr-picker",
        Lock => "bar-widget-lock",
        Logout => "bar-widget-logout",
        MemoryUsage => "bar-widget-memory-usage",
        Network => "bar-widget-network",
        NetworkUsage(NetworkUsageConfig) => "bar-widget-network-usage",
        NightLight => "bar-widget-night-light",
        Notifications(NotificationsConfig) => "bar-widget-notifications",
        PowerProfile => "bar-widget-power-profile",
        QuickSettings(QuickSettingsConfig) => "bar-widget-quick-settings",
        Reboot => "bar-widget-reboot",
        RecordingIndicator => "bar-widget-recording-indicator",
        RemovableDisks => "bar-widget-removable-disks",
        Screenshot => "bar-widget-screenshot",
        Shutdown => "bar-widget-shutdown",
        Tray(TrayConfig) => "bar-widget-tray",
        VpnIndicator => "bar-widget-vpn-indicator",
        Wallpaper => "bar-widget-wallpaper",
    }
}

impl_patch_field!(BarWidget);

impl BarWidget {
    /// A GIO action name for this widget. Built from the variant name rather
    /// than the display name, which is translated and may not be ASCII.
    pub fn action_name(&self) -> String {
        self.variant_name().to_lowercase()
    }
}
