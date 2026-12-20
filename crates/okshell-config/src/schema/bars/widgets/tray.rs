use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct TrayConfig {
    /// Expand the tray items out the other side of the button. By default they
    /// expand to the right on horizontal bars and downward on vertical bars.
    pub reverse_expand_direction: bool,
}
