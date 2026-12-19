use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::impl_patch_field;
use okshell_i18n::t;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum Position {
    Left,
    Right,
    Top,
    TopLeft,
    TopRight,
    Bottom,
    BottomLeft,
    BottomRight,
}

impl_patch_field!(Position);

impl Position {
    pub fn to_index(&self) -> u32 {
        match self {
            Position::Left => 0,
            Position::Right => 1,
            Position::Top => 2,
            Position::TopLeft => 3,
            Position::TopRight => 4,
            Position::Bottom => 5,
            Position::BottomLeft => 6,
            Position::BottomRight => 7,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => Position::Left,
            1 => Position::Right,
            2 => Position::Top,
            3 => Position::TopLeft,
            4 => Position::TopRight,
            5 => Position::Bottom,
            6 => Position::BottomLeft,
            _ => Position::BottomRight,
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            Position::Left => t!("position-left"),
            Position::Right => t!("position-right"),
            Position::Top => t!("position-top"),
            Position::TopLeft => t!("position-top-left"),
            Position::TopRight => t!("position-top-right"),
            Position::Bottom => t!("position-bottom"),
            Position::BottomLeft => t!("position-bottom-left"),
            Position::BottomRight => t!("position-bottom-right"),
        }
    }

    pub fn display_names() -> Vec<String> {
        Self::all().iter().map(|p| p.display_name()).collect()
    }

    pub fn all() -> &'static [Position] {
        &[
            Position::Left,
            Position::Right,
            Position::Top,
            Position::TopLeft,
            Position::TopRight,
            Position::Bottom,
            Position::BottomLeft,
            Position::BottomRight,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

impl_patch_field!(Orientation);
