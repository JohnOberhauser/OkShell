//! The compositor OkShell is running on, without the details of which one.
//!
//! State is returned as snapshots. Use the `watch_*` methods and
//! [`CompositorService::events`] to know when to read it again.
//!
//! To support another compositor, add a [`Backend`] variant for it.

mod hyprland;
mod types;

use futures::stream::BoxStream;
use hyprland::HyprlandBackend;
use std::sync::Arc;
pub use types::*;

enum Backend {
    Hyprland(HyprlandBackend),
}

pub struct CompositorService {
    backend: Backend,
}

impl CompositorService {
    pub(crate) async fn new() -> anyhow::Result<Arc<Self>> {
        let backend = Backend::Hyprland(HyprlandBackend::new().await?);
        Ok(Arc::new(Self { backend }))
    }

    pub fn capabilities(&self) -> Capabilities {
        match &self.backend {
            Backend::Hyprland(_) => HyprlandBackend::CAPABILITIES,
        }
    }

    pub fn windows(&self) -> Vec<Window> {
        match &self.backend {
            Backend::Hyprland(b) => b.windows(),
        }
    }

    pub fn workspaces(&self) -> Vec<Workspace> {
        match &self.backend {
            Backend::Hyprland(b) => b.workspaces(),
        }
    }

    pub fn outputs(&self) -> Vec<Output> {
        match &self.backend {
            Backend::Hyprland(b) => b.outputs(),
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
        }
    }

    /// Connector name of the output that has focus.
    pub async fn focused_output(&self) -> Option<String> {
        self.focused_workspace().await?.output
    }

    pub async fn focused_window(&self) -> Option<WindowId> {
        match &self.backend {
            Backend::Hyprland(b) => b.focused_window().await,
        }
    }

    pub fn events(&self) -> BoxStream<'_, CompositorEvent> {
        match &self.backend {
            Backend::Hyprland(b) => b.events(),
        }
    }

    /// Yields immediately, then each time a window opens or closes.
    pub fn watch_windows(&self) -> BoxStream<'static, ()> {
        match &self.backend {
            Backend::Hyprland(b) => b.watch_windows(),
        }
    }

    /// Yields immediately, then each time the workspace's layout changes.
    /// `None` if there is no such workspace.
    pub fn watch_layout(&self, workspace: &WorkspaceId) -> Option<BoxStream<'static, ()>> {
        match &self.backend {
            Backend::Hyprland(b) => b.watch_layout(workspace),
        }
    }

    /// Focuses a window, switching to its workspace.
    pub async fn focus_window(&self, window: &WindowId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_window(window).await,
        }
    }

    pub async fn close_window(&self, window: &WindowId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.close_window(window).await,
        }
    }

    pub async fn move_focused_window_to(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.move_focused_window_to(workspace).await,
        }
    }

    pub async fn focus_workspace(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_workspace(workspace).await,
        }
    }

    /// Focuses the workspace before the current one on the same output.
    pub async fn focus_previous_workspace(&self) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_previous_workspace().await,
        }
    }

    /// Focuses the workspace after the current one on the same output.
    pub async fn focus_next_workspace(&self) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_next_workspace().await,
        }
    }

    pub async fn set_layout(&self, workspace: &WorkspaceId, layout: &str) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.set_layout(workspace, layout).await,
        }
    }
}
