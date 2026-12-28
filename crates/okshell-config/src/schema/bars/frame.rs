use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Frame {
    pub enable_frame: bool,
    pub monitor_filter: Vec<String>,
    /// Space in pixels between the bars and the screen edges, and between
    /// bars. Only used when the frame isn't drawn.
    pub outer_gap: i32,
    /// Space in pixels between the bars and the menus. Only used when the
    /// frame isn't drawn.
    pub inner_gap: i32,
    /// Thickness in pixels of the frame between the notches of a bar with the
    /// Sections style. Only used when the frame is drawn.
    pub edge_thickness: i32,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            enable_frame: true,
            monitor_filter: vec![],
            outer_gap: 8,
            inner_gap: 8,
            edge_thickness: 8,
        }
    }
}
