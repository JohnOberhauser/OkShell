use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct WorkspacesConfig {
    pub font: String,
    pub use_letters: bool,
    /// Show the workspaces of every monitor, not just those of the bar's own.
    pub all_monitors: bool,
}
