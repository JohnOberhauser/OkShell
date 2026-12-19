use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::schema::common::{clamped_f64, impl_patch_field};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Matugen {
    pub preference: MatugenPreference,
    pub scheme_type: MatugenType,
    pub mode: MatugenMode,
    pub contrast: MatugenContrast,
}

impl Default for Matugen {
    fn default() -> Self {
        Self {
            preference: MatugenPreference::Darkness,
            scheme_type: MatugenType::TonalSpot,
            mode: MatugenMode::Dark,
            contrast: MatugenContrast::new(0.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum MatugenPreference {
    Darkness,
    Lightness,
    Saturation,
    LessSaturation,
    Value,
}

impl_patch_field!(MatugenPreference);

impl fmt::Display for MatugenPreference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Darkness => "darkness",
            Self::Lightness => "lightness",
            Self::Saturation => "saturation",
            Self::LessSaturation => "less-saturation",
            Self::Value => "value",
        };
        f.write_str(s)
    }
}

impl MatugenPreference {
    pub fn all() -> &'static [Self] {
        &[
            Self::Darkness,
            Self::Lightness,
            Self::Saturation,
            Self::LessSaturation,
            Self::Value,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Darkness => "Darkness",
            Self::Lightness => "Lightness",
            Self::Saturation => "Saturation",
            Self::LessSaturation => "Less Saturation",
            Self::Value => "Value",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum MatugenType {
    Content,
    Expressive,
    Fidelity,
    FruitSalad,
    Monochrome,
    Neutral,
    Rainbow,
    TonalSpot,
    Vibrant,
}

impl_patch_field!(MatugenType);

impl fmt::Display for MatugenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Content => "scheme-content",
            Self::Expressive => "scheme-expressive",
            Self::Fidelity => "scheme-fidelity",
            Self::FruitSalad => "scheme-fruit-salad",
            Self::Monochrome => "scheme-monochrome",
            Self::Neutral => "scheme-neutral",
            Self::Rainbow => "scheme-rainbow",
            Self::TonalSpot => "scheme-tonal-spot",
            Self::Vibrant => "scheme-vibrant",
        };
        f.write_str(s)
    }
}

impl MatugenType {
    pub fn all() -> &'static [Self] {
        &[
            Self::Content,
            Self::Expressive,
            Self::Fidelity,
            Self::FruitSalad,
            Self::Monochrome,
            Self::Neutral,
            Self::Rainbow,
            Self::TonalSpot,
            Self::Vibrant,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Content => "Content",
            Self::Expressive => "Expressive",
            Self::Fidelity => "Fidelity",
            Self::FruitSalad => "Fruit Salad",
            Self::Monochrome => "Monochrome",
            Self::Neutral => "Neutral",
            Self::Rainbow => "Rainbow",
            Self::TonalSpot => "Tonal Spot",
            Self::Vibrant => "Vibrant",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum MatugenMode {
    Light,
    Dark,
}

impl_patch_field!(MatugenMode);

impl fmt::Display for MatugenMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Light => "light",
            Self::Dark => "dark",
        };
        f.write_str(s)
    }
}

impl MatugenMode {
    pub fn all() -> &'static [Self] {
        &[Self::Light, Self::Dark]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

clamped_f64! {
    pub struct MatugenContrast(-1.0, 1.0);
}
