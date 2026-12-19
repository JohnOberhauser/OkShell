use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::bars::BarWidget;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct HorizontalBar {
    pub minimum_height: i32,
    pub reveal_by_default: bool,
    pub left_widgets: Vec<BarWidget>,
    pub center_widgets: Vec<BarWidget>,
    pub right_widgets: Vec<BarWidget>,
}

impl Default for HorizontalBar {
    fn default() -> Self {
        Self {
            minimum_height: 0,
            reveal_by_default: true,
            left_widgets: Vec::new(),
            center_widgets: Vec::new(),
            right_widgets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct VerticalBar {
    pub minimum_width: i32,
    pub reveal_by_default: bool,
    pub top_widgets: Vec<BarWidget>,
    pub center_widgets: Vec<BarWidget>,
    pub bottom_widgets: Vec<BarWidget>,
}

impl Default for VerticalBar {
    fn default() -> Self {
        Self {
            minimum_width: 0,
            reveal_by_default: true,
            top_widgets: Vec::new(),
            center_widgets: Vec::new(),
            bottom_widgets: Vec::new(),
        }
    }
}
