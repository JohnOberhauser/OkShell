use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::bars::BarWidget;
use crate::schema::common::impl_patch_field;
use okshell_i18n::t;

/// How a bar is drawn behind its widgets.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum BarStyle {
    /// One solid bar across the whole edge.
    #[default]
    Solid,
    /// The start, center and end widgets are each drawn separately.
    Sections,
}

impl_patch_field!(BarStyle);

impl BarStyle {
    pub fn to_index(self) -> u32 {
        match self {
            BarStyle::Solid => 0,
            BarStyle::Sections => 1,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            1 => BarStyle::Sections,
            _ => BarStyle::Solid,
        }
    }

    pub fn display_name(self) -> String {
        match self {
            BarStyle::Solid => t!("bar-style-solid"),
            BarStyle::Sections => t!("bar-style-sections"),
        }
    }

    pub fn display_names() -> Vec<String> {
        Self::all().iter().map(|s| s.display_name()).collect()
    }

    pub fn all() -> &'static [BarStyle] {
        &[BarStyle::Solid, BarStyle::Sections]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct HorizontalBar {
    pub minimum_height: i32,
    pub reveal_by_default: bool,
    pub style: BarStyle,
    pub left_widgets: Vec<BarWidget>,
    pub center_widgets: Vec<BarWidget>,
    pub right_widgets: Vec<BarWidget>,
}

impl Default for HorizontalBar {
    fn default() -> Self {
        Self {
            minimum_height: 0,
            reveal_by_default: true,
            style: BarStyle::default(),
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
    pub style: BarStyle,
    pub top_widgets: Vec<BarWidget>,
    pub center_widgets: Vec<BarWidget>,
    pub bottom_widgets: Vec<BarWidget>,
}

impl Default for VerticalBar {
    fn default() -> Self {
        Self {
            minimum_width: 0,
            reveal_by_default: true,
            style: BarStyle::default(),
            top_widgets: Vec::new(),
            center_widgets: Vec::new(),
            bottom_widgets: Vec::new(),
        }
    }
}
