use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::OrdF64;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct CavaConfig {
    pub bars: u16,
    pub bar_width: u32,
    pub autosens: bool,
    pub stereo: bool,
    pub noise_reduction: OrdF64,
    pub monstercat: OrdF64,
    pub waves: u32,
    pub low_cutoff: u32,
    pub high_cutoff: u32,
    pub flip_order: bool,
    pub mirror: bool,
    pub style: CavaStyle,
    pub fill_waveform: bool,
}

impl Default for CavaConfig {
    fn default() -> Self {
        Self {
            bars: 32,
            bar_width: 3,
            autosens: true,
            stereo: false,
            noise_reduction: OrdF64(0.77),
            monstercat: OrdF64(1.0),
            waves: 0,
            low_cutoff: 50,
            high_cutoff: 10000,
            flip_order: false,
            mirror: false,
            style: CavaStyle::Bars,
            fill_waveform: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CavaStyle {
    #[default]
    Bars,
    Waveform,
}

impl CavaStyle {
    pub const ALL: [CavaStyle; 2] = [CavaStyle::Bars, CavaStyle::Waveform];

    pub fn display_name(self) -> &'static str {
        match self {
            CavaStyle::Bars => "Bars",
            CavaStyle::Waveform => "Waveform",
        }
    }
}
