mod bar_toggle;
mod cava;
mod click_actions;
mod media_controls;
mod media_info;
mod network_usage;
mod notifications;
mod privacy;
mod quick_settings;
mod tray;
mod workspaces;

pub use bar_toggle::*;
pub use cava::*;
pub use click_actions::*;
pub use media_controls::*;
pub use media_info::*;
pub use network_usage::*;
pub use notifications::*;
pub use privacy::*;
pub use quick_settings::*;
pub use tray::*;
pub use workspaces::*;

use reactive_stores::Store;
use schemars::JsonSchema;
use serde::Serialize;

use crate::schema::common::{impl_patch_field, widget_enum};
use crate::schema::menus::SpacerConfig;

widget_enum! {
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Store, JsonSchema)]
    pub enum BarWidget {
        AudioInput(ClickActions<AudioClickAction>) => "bar-widget-audio-input",
        AudioOutput(ClickActions<AudioClickAction>) => "bar-widget-audio-output",
        AudioVisualizer(CavaConfig) | "Cava" => "bar-widget-audio-visualizer",
        BarToggle(BarToggleConfig) => "bar-widget-bar-toggle",
        Battery => "bar-widget-battery",
        Bluetooth(ClickActions<BluetoothClickAction>) => "bar-widget-bluetooth",
        Clipboard => "bar-widget-clipboard",
        Clock => "bar-widget-clock",
        CpuUsage(ClickActions<UsageClickAction>) => "bar-widget-cpu-usage",
        DiskUsage(ClickActions<UsageClickAction>) => "bar-widget-disk-usage",
        Dock | "HyprlandDock" => "bar-widget-dock",
        GpuUsage(ClickActions<UsageClickAction>) => "bar-widget-gpu-usage",
        Hibernate => "bar-widget-hibernate",
        HyprPicker => "bar-widget-hypr-picker",
        IdleInhibitor => "bar-widget-idle-inhibitor",
        LayoutSwitcher | "HyprlandLayoutSwitcher" => "bar-widget-layout-switcher",
        Lock => "bar-widget-lock",
        Logout => "bar-widget-logout",
        MediaControls(MediaControlsConfig) => "bar-widget-media-controls",
        MediaInfo(MediaInfoConfig) => "bar-widget-media-info",
        MemoryUsage(ClickActions<UsageClickAction>) => "bar-widget-memory-usage",
        Network(ClickActions<NetworkClickAction>) => "bar-widget-network",
        NetworkUsage(NetworkUsageBarConfig) => "bar-widget-network-usage",
        NightLight => "bar-widget-night-light",
        Notifications(NotificationsConfig) => "bar-widget-notifications",
        PowerProfile => "bar-widget-power-profile",
        Privacy(PrivacyConfig) => "bar-widget-privacy",
        QuickSettings(QuickSettingsConfig) => "bar-widget-quick-settings",
        Reboot => "bar-widget-reboot",
        RecordingIndicator => "bar-widget-recording-indicator",
        RemovableDisks => "bar-widget-removable-disks",
        Screenshot => "bar-widget-screenshot",
        Shutdown => "bar-widget-shutdown",
        Spacer(SpacerConfig) => "bar-widget-spacer",
        Suspend => "bar-widget-suspend",
        Tray(TrayConfig) => "bar-widget-tray",
        VpnIndicator => "bar-widget-vpn-indicator",
        Wallpaper => "bar-widget-wallpaper",
        Workspaces(WorkspacesConfig) | "HyprlandWorkspaces" => "bar-widget-workspaces",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_visualizer_loads_under_old_and_new_names() {
        let default = CavaConfig::default();
        let custom = CavaConfig {
            bars: 12,
            ..CavaConfig::default()
        };
        for name in ["Cava", "AudioVisualizer"] {
            for (yaml, config) in [
                (name.to_string(), &default),
                (format!("{name}:"), &default),
                (format!("{name}: {{ bars: 12 }}"), &custom),
                (format!("!{name} {{ bars: 12 }}"), &custom),
            ] {
                let loaded: BarWidget = serde_yaml::from_str(&yaml).unwrap();
                assert_eq!(loaded, BarWidget::AudioVisualizer(config.clone()), "{yaml}");
            }
        }
    }

    #[test]
    fn audio_visualizer_saves_under_the_new_name() {
        let widget = BarWidget::AudioVisualizer(CavaConfig::default());
        let yaml = serde_yaml::to_string(&widget).unwrap();
        assert!(yaml.starts_with("!AudioVisualizer"), "{yaml}");
    }

    #[test]
    fn hyprland_widgets_load_under_old_and_new_names() {
        let custom = WorkspacesConfig {
            use_letters: true,
            ..WorkspacesConfig::default()
        };
        for (yaml, widget) in [
            ("HyprlandDock", BarWidget::Dock),
            ("Dock", BarWidget::Dock),
            ("HyprlandLayoutSwitcher", BarWidget::LayoutSwitcher),
            ("LayoutSwitcher", BarWidget::LayoutSwitcher),
            (
                "HyprlandWorkspaces",
                BarWidget::Workspaces(WorkspacesConfig::default()),
            ),
            (
                "!HyprlandWorkspaces { use_letters: true }",
                BarWidget::Workspaces(custom.clone()),
            ),
            (
                "!Workspaces { use_letters: true }",
                BarWidget::Workspaces(custom),
            ),
        ] {
            let loaded: BarWidget = serde_yaml::from_str(yaml).unwrap();
            assert_eq!(loaded, widget, "{yaml}");

            let saved = serde_yaml::to_string(&loaded).unwrap();
            assert!(!saved.contains("Hyprland"), "{saved}");
        }
    }
}
