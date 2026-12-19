use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::impl_patch_field;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum ContentFit {
    Contain,
    Cover,
    Fill,
    ScaleDown,
}

impl_patch_field!(ContentFit);

impl ContentFit {
    pub fn to_index(&self) -> u32 {
        match self {
            ContentFit::Contain => 0,
            ContentFit::Cover => 1,
            ContentFit::Fill => 2,
            ContentFit::ScaleDown => 3,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => ContentFit::Contain,
            1 => ContentFit::Cover,
            2 => ContentFit::Fill,
            _ => ContentFit::ScaleDown,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            ContentFit::Contain => "Contain",
            ContentFit::Cover => "Cover",
            ContentFit::Fill => "Fill",
            ContentFit::ScaleDown => "Scale Down",
        }
    }

    pub fn display_names() -> Vec<&'static str> {
        Self::all().iter().map(|p| p.display_name()).collect()
    }

    pub fn all() -> &'static [ContentFit] {
        &[
            ContentFit::Contain,
            ContentFit::Cover,
            ContentFit::Fill,
            ContentFit::ScaleDown,
        ]
    }
}
