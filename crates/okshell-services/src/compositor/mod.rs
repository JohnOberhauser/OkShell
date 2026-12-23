//! The compositor OkShell is running on, without the details of which one.
//!
//! State is returned as snapshots. Use the `watch_*` methods and
//! [`CompositorService::events`] to know when to read it again.
//!
//! To support another compositor, add a [`Backend`] variant for it.

mod hyprland;
mod niri;
mod types;

use anyhow::bail;
use futures::stream::BoxStream;
use hyprland::HyprlandBackend;
use niri::NiriBackend;
use std::path::{Path, PathBuf};
use std::sync::Arc;
pub use types::*;

enum Backend {
    Hyprland(HyprlandBackend),
    Niri(NiriBackend),
}

pub struct CompositorService {
    backend: Backend,
}

impl CompositorService {
    pub(crate) async fn new() -> anyhow::Result<Arc<Self>> {
        let env = |key: &str| std::env::var(key).ok().filter(|value| !value.is_empty());
        let backend = match detect(env) {
            Some(Compositor::Hyprland) => Backend::Hyprland(HyprlandBackend::new().await?),
            Some(Compositor::Niri(socket)) => Backend::Niri(NiriBackend::new(&socket).await?),
            None => bail!("OkShell needs Hyprland or niri, and neither is running"),
        };
        Ok(Arc::new(Self { backend }))
    }

    pub fn capabilities(&self) -> Capabilities {
        match &self.backend {
            Backend::Hyprland(_) => HyprlandBackend::CAPABILITIES,
            Backend::Niri(_) => NiriBackend::CAPABILITIES,
        }
    }

    pub fn windows(&self) -> Vec<Window> {
        match &self.backend {
            Backend::Hyprland(b) => b.windows(),
            Backend::Niri(b) => b.windows(),
        }
    }

    pub fn workspaces(&self) -> Vec<Workspace> {
        match &self.backend {
            Backend::Hyprland(b) => b.workspaces(),
            Backend::Niri(b) => b.workspaces(),
        }
    }

    pub fn outputs(&self) -> Vec<Output> {
        match &self.backend {
            Backend::Hyprland(b) => b.outputs(),
            Backend::Niri(b) => b.outputs(),
        }
    }

    /// The workspaces being shown on any output.
    pub fn active_workspaces(&self) -> Vec<WorkspaceId> {
        self.outputs()
            .into_iter()
            .flat_map(|output| output.active_workspaces)
            .collect()
    }

    /// The workspace being shown on the output with this connector name.
    pub fn active_workspace_on(&self, output: &str) -> Option<Workspace> {
        let active = self.active_workspaces();
        self.workspaces()
            .into_iter()
            .find(|w| w.output.as_deref() == Some(output) && active.contains(&w.id))
    }

    /// The workspace that has focus.
    pub async fn focused_workspace(&self) -> Option<Workspace> {
        match &self.backend {
            Backend::Hyprland(b) => b.focused_workspace().await,
            Backend::Niri(b) => b.focused_workspace().await,
        }
    }

    /// Connector name of the output that has focus.
    pub async fn focused_output(&self) -> Option<String> {
        self.focused_workspace().await?.output
    }

    pub async fn focused_window(&self) -> Option<WindowId> {
        match &self.backend {
            Backend::Hyprland(b) => b.focused_window().await,
            Backend::Niri(b) => b.focused_window().await,
        }
    }

    pub fn events(&self) -> BoxStream<'_, CompositorEvent> {
        match &self.backend {
            Backend::Hyprland(b) => b.events(),
            Backend::Niri(b) => b.events(),
        }
    }

    /// What is being captured, such as output names and window titles, each time
    /// that changes. A name is empty if it isn't known. There's one for each
    /// capture, so the list is only empty when nothing is being captured.
    pub fn watch_screencasts(&self) -> BoxStream<'_, Vec<String>> {
        match &self.backend {
            Backend::Hyprland(b) => b.watch_screencasts(),
            Backend::Niri(b) => b.watch_screencasts(),
        }
    }

    /// Yields immediately, then each time a window opens or closes.
    pub fn watch_windows(&self) -> BoxStream<'static, ()> {
        match &self.backend {
            Backend::Hyprland(b) => b.watch_windows(),
            Backend::Niri(b) => b.watch_windows(),
        }
    }

    /// Yields immediately, then each time the workspace's layout changes.
    /// `None` if there is no such workspace.
    pub fn watch_layout(&self, workspace: &WorkspaceId) -> Option<BoxStream<'static, ()>> {
        match &self.backend {
            Backend::Hyprland(b) => b.watch_layout(workspace),
            Backend::Niri(b) => b.watch_layout(workspace),
        }
    }

    /// Focuses a window, switching to its workspace.
    pub async fn focus_window(&self, window: &WindowId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_window(window).await,
            Backend::Niri(b) => b.focus_window(window).await,
        }
    }

    pub async fn close_window(&self, window: &WindowId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.close_window(window).await,
            Backend::Niri(b) => b.close_window(window).await,
        }
    }

    pub async fn move_focused_window_to(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.move_focused_window_to(workspace).await,
            Backend::Niri(b) => b.move_focused_window_to(workspace).await,
        }
    }

    pub async fn focus_workspace(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_workspace(workspace).await,
            Backend::Niri(b) => b.focus_workspace(workspace).await,
        }
    }

    /// Focuses the workspace before the current one on the same output.
    pub async fn focus_previous_workspace(&self) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_previous_workspace().await,
            Backend::Niri(b) => b.focus_previous_workspace().await,
        }
    }

    /// Focuses the workspace after the current one on the same output.
    pub async fn focus_next_workspace(&self) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_next_workspace().await,
            Backend::Niri(b) => b.focus_next_workspace().await,
        }
    }

    pub async fn set_layout(&self, workspace: &WorkspaceId, layout: &str) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.set_layout(workspace, layout).await,
            Backend::Niri(b) => b.set_layout(workspace, layout).await,
        }
    }
}

#[derive(Debug, PartialEq)]
enum Compositor {
    Hyprland,
    /// With the path of its socket.
    Niri(PathBuf),
}

/// Finds the compositor the shell's own windows will be shown by. When one runs
/// in a window of the other, the variables of both are set.
fn detect(env: impl Fn(&str) -> Option<String>) -> Option<Compositor> {
    let hyprland = env("HYPRLAND_INSTANCE_SIGNATURE").is_some();
    let niri = env("NIRI_SOCKET").map(PathBuf::from);

    match niri {
        Some(socket) if !hyprland || is_socket_of(&socket, env("WAYLAND_DISPLAY")) => {
            Some(Compositor::Niri(socket))
        }
        _ => hyprland.then_some(Compositor::Hyprland),
    }
}

/// niri names its socket after its display: `niri.wayland-1.1234.sock`.
fn is_socket_of(socket: &Path, display: Option<String>) -> bool {
    let (Some(name), Some(display)) = (socket.file_name().and_then(|n| n.to_str()), display) else {
        return false;
    };
    name.starts_with(&format!("niri.{display}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect_with(vars: &[(&str, &str)]) -> Option<Compositor> {
        detect(|key| {
            vars.iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.to_string())
        })
    }

    #[test]
    fn detects_the_compositor() {
        let hyprland = ("HYPRLAND_INSTANCE_SIGNATURE", "abc");
        let niri = ("NIRI_SOCKET", "/run/user/1000/niri.wayland-2.42.sock");
        let on_niri = Some(Compositor::Niri(niri.1.into()));

        assert_eq!(detect_with(&[]), None);
        assert_eq!(detect_with(&[hyprland]), Some(Compositor::Hyprland));
        assert_eq!(detect_with(&[niri]), on_niri);
        // niri in a window of Hyprland, and the other way around.
        assert_eq!(
            detect_with(&[hyprland, niri, ("WAYLAND_DISPLAY", "wayland-2")]),
            on_niri
        );
        assert_eq!(
            detect_with(&[hyprland, niri, ("WAYLAND_DISPLAY", "wayland-1")]),
            Some(Compositor::Hyprland)
        );
    }

    #[test]
    fn workspaces_are_shown_in_order() {
        let workspace = |output: &str, position, label: &str| Workspace {
            id: WorkspaceId(format!("{output}-{label}")),
            name: label.into(),
            label: label.into(),
            position,
            output: Some(output.into()),
            special: false,
            layout: None,
        };
        let mut workspaces = [
            workspace("DP-2", Some(1), "1"),
            workspace("DP-1", None, "web"),
            workspace("DP-1", Some(10), "10"),
            workspace("DP-1", None, "chat"),
            workspace("DP-1", Some(2), "2"),
        ];
        workspaces.sort_by(Workspace::display_order);
        let ids: Vec<_> = workspaces.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(
            ids,
            ["DP-1-2", "DP-1-10", "DP-1-chat", "DP-1-web", "DP-2-1"]
        );
    }
}
