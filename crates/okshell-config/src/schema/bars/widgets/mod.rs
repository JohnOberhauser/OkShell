mod bar_toggle;
mod cava;
mod hyprland_workspaces;
mod quick_settings;

pub use bar_toggle::*;
pub use cava::*;
pub use hyprland_workspaces::*;
pub use quick_settings::*;

use reactive_stores::Store;
use schemars::JsonSchema;
use serde::Serialize;

use crate::schema::common::{impl_patch_field, widget_enum};

widget_enum! {
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Store, JsonSchema)]
    pub enum BarWidget {
        AudioInput => "Audio Input",
        AudioOutput => "Audio Output",
        BarToggle(BarToggleConfig) => "Bar Toggle",
        Battery => "Battery",
        Bluetooth => "Bluetooth",
        Cava(CavaConfig) => "Cava",
        Clipboard => "Clipboard",
        Clock => "Clock",
        CpuUsage => "CPU Usage",
        DiskUsage => "Disk Usage",
        HyprlandDock => "Hyprland Dock",
        HyprlandLayoutSwitcher => "Hyprland Layout Switcher",
        HyprlandWorkspaces(HyprlandWorkspacesConfig) => "Hyprland Workspaces",
        HyprPicker => "HyprPicker",
        Lock => "Lock",
        Logout => "Logout",
        MemoryUsage => "Memory Usage",
        Network => "Network",
        NightLight => "Night Light",
        Notifications => "Notifications",
        PowerProfile => "Power Profile",
        QuickSettings(QuickSettingsConfig) => "Quick Settings",
        Reboot => "Reboot",
        RecordingIndicator => "Recording Indicator",
        Screenshot => "Screenshot",
        Shutdown => "Shutdown",
        Tray => "Tray",
        VpnIndicator => "VPN Indicator",
        Wallpaper => "Wallpaper",
    }
}

impl_patch_field!(BarWidget);

impl BarWidget {
    pub fn action_name(&self) -> String {
        self.display_name().to_lowercase().replace(' ', "-")
    }
}
