use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct SpacerConfig {
    pub size: i32,
}

impl Default for SpacerConfig {
    fn default() -> Self {
        Self { size: 20 }
    }
}
