//! The compositor OkShell is running on, without the details of which one.
//!
//! State is returned as snapshots. Use the `watch_*` methods and
//! [`CompositorService::events`] to know when to read it again.
//!
//! To support another compositor, add a [`Backend`] variant for it.

mod hyprland;
mod niri;
mod socket;
mod sway;
mod types;
mod umbriel;

use anyhow::bail;
use futures::stream::BoxStream;
use hyprland::HyprlandBackend;
use niri::NiriBackend;
use std::path::PathBuf;
use std::sync::Arc;
use sway::SwayBackend;
use tokio::net::UnixStream;
pub use types::*;
use umbriel::UmbrielBackend;

enum Backend {
    Hyprland(HyprlandBackend),
    Niri(NiriBackend),
    Sway(SwayBackend),
    Umbriel(UmbrielBackend),
}

pub struct CompositorService {
    backend: Backend,
}

impl CompositorService {
    pub(crate) async fn new() -> anyhow::Result<Arc<Self>> {
        let env = |key: &str| std::env::var(key).ok().filter(|value| !value.is_empty());
        let sway_has_display = sway_has_display(env).await;
        let backend = match detect(env, sway_has_display) {
            Some(Compositor::Hyprland) => Backend::Hyprland(HyprlandBackend::new().await?),
            Some(Compositor::Niri(socket)) => Backend::Niri(NiriBackend::new(&socket).await?),
            Some(Compositor::Sway(socket)) => Backend::Sway(SwayBackend::new(&socket).await?),
            Some(Compositor::Umbriel(socket)) => {
                Backend::Umbriel(UmbrielBackend::new(&socket).await?)
            }
            None => {
                bail!("OkShell needs Hyprland, niri, Sway or Umbriel, and none of them is running")
            }
        };
        Ok(Arc::new(Self { backend }))
    }

    pub fn capabilities(&self) -> Capabilities {
        match &self.backend {
            Backend::Hyprland(_) => HyprlandBackend::CAPABILITIES,
            Backend::Niri(_) => NiriBackend::CAPABILITIES,
            Backend::Sway(_) => SwayBackend::CAPABILITIES,
            Backend::Umbriel(_) => UmbrielBackend::CAPABILITIES,
        }
    }

    /// Updates what the compositor doesn't send events for, which can be the
    /// geometry of windows. The other methods return the last known state.
    pub async fn refresh(&self) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Sway(b) => b.refresh().await,
            Backend::Hyprland(_) | Backend::Niri(_) | Backend::Umbriel(_) => Ok(()),
        }
    }

    pub fn windows(&self) -> Vec<Window> {
        match &self.backend {
            Backend::Hyprland(b) => b.windows(),
            Backend::Niri(b) => b.windows(),
            Backend::Sway(b) => b.windows(),
            Backend::Umbriel(b) => b.windows(),
        }
    }

    pub fn workspaces(&self) -> Vec<Workspace> {
        match &self.backend {
            Backend::Hyprland(b) => b.workspaces(),
            Backend::Niri(b) => b.workspaces(),
            Backend::Sway(b) => b.workspaces(),
            Backend::Umbriel(b) => b.workspaces(),
        }
    }

    pub fn outputs(&self) -> Vec<Output> {
        match &self.backend {
            Backend::Hyprland(b) => b.outputs(),
            Backend::Niri(b) => b.outputs(),
            Backend::Sway(b) => b.outputs(),
            Backend::Umbriel(b) => b.outputs(),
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
            Backend::Sway(b) => b.focused_workspace().await,
            Backend::Umbriel(b) => b.focused_workspace().await,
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
            Backend::Sway(b) => b.focused_window().await,
            Backend::Umbriel(b) => b.focused_window().await,
        }
    }

    pub fn events(&self) -> BoxStream<'_, CompositorEvent> {
        match &self.backend {
            Backend::Hyprland(b) => b.events(),
            Backend::Niri(b) => b.events(),
            Backend::Sway(b) => b.events(),
            Backend::Umbriel(b) => b.events(),
        }
    }

    /// What is being captured, such as output names and window titles, each time
    /// that changes. A name is empty if it isn't known. There's one for each
    /// capture, so the list is only empty when nothing is being captured.
    pub fn watch_screencasts(&self) -> BoxStream<'_, Vec<String>> {
        match &self.backend {
            Backend::Hyprland(b) => b.watch_screencasts(),
            Backend::Niri(b) => b.watch_screencasts(),
            Backend::Sway(b) => b.watch_screencasts(),
            Backend::Umbriel(b) => b.watch_screencasts(),
        }
    }

    /// Yields immediately, then each time a window opens or closes.
    pub fn watch_windows(&self) -> BoxStream<'static, ()> {
        match &self.backend {
            Backend::Hyprland(b) => b.watch_windows(),
            Backend::Niri(b) => b.watch_windows(),
            Backend::Sway(b) => b.watch_windows(),
            Backend::Umbriel(b) => b.watch_windows(),
        }
    }

    /// Yields immediately, then each time the workspace's layout changes.
    /// `None` if there is no such workspace.
    pub fn watch_layout(&self, workspace: &WorkspaceId) -> Option<BoxStream<'static, ()>> {
        match &self.backend {
            Backend::Hyprland(b) => b.watch_layout(workspace),
            Backend::Niri(b) => b.watch_layout(workspace),
            Backend::Sway(b) => b.watch_layout(workspace),
            Backend::Umbriel(b) => b.watch_layout(workspace),
        }
    }

    /// Focuses a window, switching to its workspace.
    pub async fn focus_window(&self, window: &WindowId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_window(window).await,
            Backend::Niri(b) => b.focus_window(window).await,
            Backend::Sway(b) => b.focus_window(window).await,
            Backend::Umbriel(b) => b.focus_window(window).await,
        }
    }

    pub async fn close_window(&self, window: &WindowId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.close_window(window).await,
            Backend::Niri(b) => b.close_window(window).await,
            Backend::Sway(b) => b.close_window(window).await,
            Backend::Umbriel(b) => b.close_window(window).await,
        }
    }

    pub async fn move_focused_window_to(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.move_focused_window_to(workspace).await,
            Backend::Niri(b) => b.move_focused_window_to(workspace).await,
            Backend::Sway(b) => b.move_focused_window_to(workspace).await,
            Backend::Umbriel(b) => b.move_focused_window_to(workspace).await,
        }
    }

    pub async fn focus_workspace(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_workspace(workspace).await,
            Backend::Niri(b) => b.focus_workspace(workspace).await,
            Backend::Sway(b) => b.focus_workspace(workspace).await,
            Backend::Umbriel(b) => b.focus_workspace(workspace).await,
        }
    }

    /// Focuses the workspace before the current one on the same output.
    pub async fn focus_previous_workspace(&self) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_previous_workspace().await,
            Backend::Niri(b) => b.focus_previous_workspace().await,
            Backend::Sway(b) => b.focus_previous_workspace().await,
            Backend::Umbriel(b) => b.focus_previous_workspace().await,
        }
    }

    /// Focuses the workspace after the current one on the same output.
    pub async fn focus_next_workspace(&self) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.focus_next_workspace().await,
            Backend::Niri(b) => b.focus_next_workspace().await,
            Backend::Sway(b) => b.focus_next_workspace().await,
            Backend::Umbriel(b) => b.focus_next_workspace().await,
        }
    }

    /// Ends the session, if stopping the systemd user manager wouldn't end it.
    /// Returns whether it did.
    pub async fn exit(&self) -> anyhow::Result<bool> {
        match &self.backend {
            Backend::Hyprland(b) => b.exit().await,
            Backend::Sway(b) => b.exit().await,
            Backend::Niri(_) | Backend::Umbriel(_) => Ok(false),
        }
    }

    pub async fn set_layout(&self, workspace: &WorkspaceId, layout: &str) -> anyhow::Result<()> {
        match &self.backend {
            Backend::Hyprland(b) => b.set_layout(workspace, layout).await,
            Backend::Niri(b) => b.set_layout(workspace, layout).await,
            Backend::Sway(b) => b.set_layout(workspace, layout).await,
            Backend::Umbriel(b) => b.set_layout(workspace, layout).await,
        }
    }
}

#[derive(Debug, PartialEq)]
enum Compositor {
    Hyprland,
    /// With the path of its socket.
    Niri(PathBuf),
    /// With the path of its socket.
    Sway(PathBuf),
    /// With the path of its socket.
    Umbriel(PathBuf),
}

/// Whether Sway is what `WAYLAND_DISPLAY` connects to. Neither the name of its
/// IPC socket nor its variable says, so this compares who owns both sockets.
async fn sway_has_display(env: impl Fn(&str) -> Option<String>) -> bool {
    async fn owner(socket: PathBuf) -> Option<i32> {
        let stream = UnixStream::connect(socket).await.ok()?;
        stream.peer_cred().ok()?.pid()
    }

    let (Some(sway), Some(display)) = (env("SWAYSOCK"), env("WAYLAND_DISPLAY")) else {
        return false;
    };
    // The display can also be a full path, which `join` keeps as it is.
    let display = PathBuf::from(env("XDG_RUNTIME_DIR").unwrap_or_default()).join(display);
    let sway = owner(sway.into()).await;
    sway.is_some() && sway == owner(display).await
}

/// Finds the compositor the shell's own windows will be shown by. When one runs
/// in a window of another, the variables of both are set.
///
/// A variable can also be left over from an earlier session, so Sway's comes
/// last unless it's known to have the display.
fn detect(env: impl Fn(&str) -> Option<String>, sway_has_display: bool) -> Option<Compositor> {
    let hyprland = env("HYPRLAND_INSTANCE_SIGNATURE").is_some();
    let niri = env("NIRI_SOCKET").map(PathBuf::from);
    let sway = env("SWAYSOCK").map(PathBuf::from);
    let umbriel = env("UMBRIEL_SOCKET").map(PathBuf::from);

    if sway_has_display && let Some(socket) = &sway {
        return Some(Compositor::Sway(socket.clone()));
    }

    // niri and Umbriel name their socket after their display, such as
    // `niri.wayland-1.1234.sock` and `umbriel-wayland-1.sock`.
    if let Some(display) = env("WAYLAND_DISPLAY") {
        let on_display = |socket: &PathBuf, prefix: &str| {
            let name = socket.file_name().and_then(|name| name.to_str());
            name.is_some_and(|name| name.starts_with(&format!("{prefix}{display}.")))
        };
        if let Some(socket) = umbriel.as_ref().filter(|s| on_display(s, "umbriel-")) {
            return Some(Compositor::Umbriel(socket.clone()));
        }
        if let Some(socket) = niri.as_ref().filter(|s| on_display(s, "niri.")) {
            return Some(Compositor::Niri(socket.clone()));
        }
    }

    // Hyprland's variable doesn't say which display it is.
    if hyprland {
        return Some(Compositor::Hyprland);
    }
    niri.map(Compositor::Niri)
        .or_else(|| umbriel.map(Compositor::Umbriel))
        .or_else(|| sway.map(Compositor::Sway))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect_with(vars: &[(&str, &str)]) -> Option<Compositor> {
        detect(|key| var(vars, key), false)
    }

    fn var(vars: &[(&str, &str)], key: &str) -> Option<String> {
        let found = vars.iter().find(|(k, _)| *k == key);
        found.map(|(_, v)| v.to_string())
    }

    #[test]
    fn detects_sway_by_its_display() {
        let hyprland = ("HYPRLAND_INSTANCE_SIGNATURE", "abc");
        let sway = ("SWAYSOCK", "/run/user/1000/sway-ipc.1000.42.sock");
        let on_sway = Some(Compositor::Sway(sway.1.into()));
        assert_eq!(detect_with(&[sway]), on_sway);
        assert_eq!(detect_with(&[hyprland, sway]), Some(Compositor::Hyprland));
        let vars = [hyprland, sway];
        assert_eq!(detect(|key| var(&vars, key), true), on_sway);
    }

    #[tokio::test]
    async fn sway_has_the_display_if_it_owns_both_sockets() {
        let dir = std::env::temp_dir().join(format!("okshell-sway-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sway = dir.join("sway.sock");
        let _sway = tokio::net::UnixListener::bind(&sway).unwrap();
        let _display = tokio::net::UnixListener::bind(dir.join("wayland-1")).unwrap();

        let has_display = async |display: &str| {
            let vars = [
                ("SWAYSOCK", sway.to_str().unwrap()),
                ("XDG_RUNTIME_DIR", dir.to_str().unwrap()),
                ("WAYLAND_DISPLAY", display),
            ];
            sway_has_display(|key| var(&vars, key)).await
        };
        assert!(has_display("wayland-1").await);
        assert!(!has_display("wayland-2").await);
        std::fs::remove_dir_all(&dir).unwrap();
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

        let umbriel = ("UMBRIEL_SOCKET", "/run/user/1000/umbriel-wayland-3.sock");
        let on_umbriel = Some(Compositor::Umbriel(umbriel.1.into()));
        assert_eq!(detect_with(&[umbriel]), on_umbriel);
        for (display, expected) in [
            ("wayland-1", Some(Compositor::Hyprland)),
            ("wayland-2", on_niri),
            ("wayland-3", on_umbriel),
        ] {
            let display = ("WAYLAND_DISPLAY", display);
            assert_eq!(detect_with(&[hyprland, niri, umbriel, display]), expected);
        }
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
            closes_when_left: false,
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
