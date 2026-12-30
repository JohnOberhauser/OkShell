use std::cmp::Ordering;
use std::fmt;

/// Identifies a window. Opaque: only the backend that made it knows its format.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowId(pub(super) String);

/// Identifies a workspace. Opaque: show the user [`Workspace::label`] instead.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkspaceId(pub(super) String);

impl WorkspaceId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WorkspaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// A snapshot of an open window.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub id: WindowId,
    /// Its identifier in the `ext-foreign-toplevel-list-v1` protocol, which
    /// portals use. `None` if the compositor doesn't say.
    pub toplevel_id: Option<String>,
    /// The Wayland app id, or the class of an X11 window.
    pub app_id: String,
    pub title: String,
    pub pid: Option<i32>,
    /// Several on compositors with tags, where a window can have more than one.
    pub workspaces: Vec<WorkspaceId>,
    /// Connector name of the output the window is on.
    pub output: Option<String>,
    /// In global coordinates. `None` if the compositor doesn't report it, see
    /// [`Capabilities::window_geometry`].
    pub geometry: Option<Rect>,
    /// Not mapped, minimized, or hidden behind another window.
    pub hidden: bool,
    /// How recently the window was focused. The lowest is the most recent.
    pub focus_rank: i32,
}

/// A snapshot of a workspace.
#[derive(Debug, Clone, PartialEq)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub name: String,
    /// The short number or name to show the user. Can change while the
    /// workspace is open, and be the same as on another output.
    pub label: String,
    /// Where the workspace goes among those on its output. `None` puts it after
    /// the ones that have a position.
    pub position: Option<i64>,
    /// Connector name of the output the workspace is on, if any.
    pub output: Option<String>,
    /// A scratchpad rather than a regular workspace.
    pub special: bool,
    /// Name of the tiling layout. `None` if the compositor doesn't have
    /// layouts, see [`Capabilities::layouts`].
    pub layout: Option<String>,
    /// Empty, and will be closed by the compositor once it isn't being shown. Only set
    /// on compositors that report the closing separately from the switch away.
    pub closes_when_left: bool,
}

impl Workspace {
    /// Orders workspaces by output, then by position, then by label.
    pub fn display_order(&self, other: &Self) -> Ordering {
        let key = |w: &Self| (w.output.clone(), w.position.is_none(), w.position);
        key(self)
            .cmp(&key(other))
            .then_with(|| self.label.cmp(&other.label))
    }
}

/// A snapshot of a monitor.
#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    /// Connector name, such as `DP-1`.
    pub name: String,
    /// Position in global coordinates.
    pub x: i32,
    pub y: i32,
    /// Resolution in physical pixels.
    pub width: i32,
    pub height: i32,
    pub scale: f64,
    pub focused: bool,
    /// The workspaces being shown. Several on compositors with tags.
    pub active_workspaces: Vec<WorkspaceId>,
}

/// Something that changed. The service's state is already up to date when the
/// event arrives.
#[derive(Debug, Clone, PartialEq)]
pub enum CompositorEvent {
    /// An output switched to another workspace.
    ActiveWorkspaceChanged,
    /// Workspaces or outputs were added, removed, moved or renamed.
    WorkspacesChanged,
    /// `None` if no window has focus.
    FocusedWindowChanged(Option<WindowId>),
}

/// What the running compositor supports, so the UI can hide what it doesn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    /// Windows report where they are, which picking a window to capture needs.
    pub window_geometry: bool,
    /// The layouts a workspace can be changed to. Empty if there is no choice.
    pub layouts: &'static [&'static str],
}
