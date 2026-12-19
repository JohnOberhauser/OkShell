use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use wayle_weather::TemperatureUnit;

use crate::schema::common::impl_patch_field;
use okshell_i18n::t;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Store, JsonSchema)]
#[serde()]
pub enum TemperatureUnitConfig {
    #[default]
    Metric,
    Imperial,
}

impl_patch_field!(TemperatureUnitConfig);

impl From<TemperatureUnitConfig> for TemperatureUnit {
    fn from(u: TemperatureUnitConfig) -> Self {
        match u {
            TemperatureUnitConfig::Metric => TemperatureUnit::Metric,
            TemperatureUnitConfig::Imperial => TemperatureUnit::Imperial,
        }
    }
}

impl TemperatureUnitConfig {
    pub fn all() -> &'static [Self] {
        &[Self::Metric, Self::Imperial]
    }

    pub fn label(&self) -> String {
        match self {
            Self::Metric => t!("temperature-unit-metric"),
            Self::Imperial => t!("temperature-unit-imperial"),
        }
    }
}
