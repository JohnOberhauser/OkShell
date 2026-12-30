use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::bars::NetworkUsageConfig;

/// Which parts of a usage widget are shown.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct UsageMenuWidgetConfig {
    /// Show the current values as text.
    pub show_details: bool,
    /// Show the current usage as bars.
    pub show_bars: bool,
    /// Show a graph of the last few minutes.
    pub show_graph: bool,
    /// The height of the graph in pixels, not counting its labels.
    pub graph_height: u32,
}

impl Default for UsageMenuWidgetConfig {
    fn default() -> Self {
        Self {
            show_details: true,
            show_bars: true,
            show_graph: true,
            graph_height: 60,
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
    fn hidden_parts_survive_saving() {
        let parts = UsageMenuWidgetConfig {
            show_bars: false,
            graph_height: 120,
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
