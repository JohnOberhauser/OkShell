use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use wayle_weather::LocationQuery;

use crate::schema::common::{OrdF64, impl_patch_field};
use okshell_i18n::t;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(tag = "type")]
pub enum LocationQueryConfig {
    Coordinates { lat: OrdF64, lon: OrdF64 },
    City { name: String, country: String },
}

impl From<LocationQueryConfig> for LocationQuery {
    fn from(c: LocationQueryConfig) -> Self {
        match c {
            LocationQueryConfig::Coordinates { lat, lon } => LocationQuery::Coordinates {
                lat: lat.0,
                lon: lon.0,
            },
            LocationQueryConfig::City { name, country } => LocationQuery::City {
                name,
                country: Some(country),
            },
        }
    }
}

impl_patch_field!(LocationQueryConfig);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocationQueryType {
    Coordinates,
    City,
}

impl LocationQueryType {
    pub fn all() -> &'static [Self] {
        &[Self::Coordinates, Self::City]
    }

    pub fn label(&self) -> String {
        match self {
            Self::Coordinates => t!("location-source-coordinates"),
            Self::City => t!("location-source-city"),
        }
    }
}

impl LocationQueryConfig {
    pub fn kind(&self) -> LocationQueryType {
        match self {
            Self::Coordinates { .. } => LocationQueryType::Coordinates,
            Self::City { .. } => LocationQueryType::City,
        }
    }
}
