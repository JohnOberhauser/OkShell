use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::bars::NetworkUsageConfig;

/// Which parts of a usage widget are shown, and its height.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct UsageMenuWidgetConfig {
    /// Show the current values as text.
    pub show_details: bool,
    /// Show the current usage as bars.
    pub show_bars: bool,
    /// Show a graph of the last few minutes.
    pub show_graph: bool,
    /// The minimum height of the whole widget in pixels. The graph fills the free space.
    pub min_height: u32,
}

impl Default for UsageMenuWidgetConfig {
    fn default() -> Self {
        Self {
            show_details: true,
            show_bars: true,
            show_graph: true,
            min_height: 280,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct NetworkUsageMenuWidgetConfig {
    #[serde(flatten)]
    pub usage: NetworkUsageConfig,
    #[serde(flatten)]
    pub parts: UsageMenuWidgetConfig,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::menus::MenuWidget;

    #[test]
    fn configs_from_before_the_graphs_still_load() {
        let widgets: Vec<MenuWidget> =
            serde_yaml::from_str("[CpuUsage, NetworkUsage: { max_speed_mbps: 50 }]").unwrap();
        let expected = [
            MenuWidget::CpuUsage(UsageMenuWidgetConfig::default()),
            MenuWidget::NetworkUsage(NetworkUsageMenuWidgetConfig {
                usage: NetworkUsageConfig { max_speed_mbps: 50 },
                parts: UsageMenuWidgetConfig::default(),
            }),
        ];
        assert_eq!(widgets, expected);
    }

    #[test]
    fn configs_with_the_old_graph_height_still_load() {
        let widgets: Vec<MenuWidget> = serde_yaml::from_str(
            "[CpuUsage: { graph_height: 90 }, NetworkUsage: { graph_height: 90 }]",
        )
        .unwrap();
        let expected = [
            MenuWidget::CpuUsage(UsageMenuWidgetConfig::default()),
            MenuWidget::NetworkUsage(NetworkUsageMenuWidgetConfig::default()),
        ];
        assert_eq!(widgets, expected);
    }

    #[test]
    fn hidden_parts_survive_saving() {
        let parts = UsageMenuWidgetConfig {
            show_bars: false,
            min_height: 240,
            ..Default::default()
        };
        let widgets = vec![
            MenuWidget::GpuUsage(parts.clone()),
            MenuWidget::NetworkUsage(NetworkUsageMenuWidgetConfig {
                parts,
                ..Default::default()
            }),
        ];
        let yaml = serde_yaml::to_string(&widgets).unwrap();
        assert_eq!(
            serde_yaml::from_str::<Vec<MenuWidget>>(&yaml).unwrap(),
            widgets
        );
    }
}
