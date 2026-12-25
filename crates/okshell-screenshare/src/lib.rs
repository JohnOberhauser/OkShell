//! What `okshellshare` and the shell's screen share picker send each other, as
//! JSON over D-Bus. It's the same for every portal: `okshellshare` translates.

use serde::{Deserialize, Serialize};

/// What the user can choose from.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareRequest {
    pub monitors: bool,
    pub regions: bool,
    pub workspaces: bool,
    pub windows: Vec<ShareWindow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareWindow {
    /// The portal's id for the window.
    pub id: String,
    /// Empty if the portal doesn't say.
    pub app_id: String,
    pub title: String,
}

/// What the user chose. The picker replies with an empty string if they
/// cancelled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ShareSelection {
    Monitor {
        output: String,
    },
    /// In logical coordinates, relative to the output.
    Region {
        output: String,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    },
    Workspace {
        name: String,
    },
    Window {
        id: String,
    },
}
