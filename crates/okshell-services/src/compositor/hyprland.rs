use super::socket::run_by_systemd;
use super::{
    Capabilities, CompositorEvent, Output, Rect, Window, WindowId, Workspace, WorkspaceId,
};
use futures::StreamExt;
use futures::future::ready;
use futures::stream::BoxStream;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use wayle_hyprland::{Address, HyprlandEvent, HyprlandService, ScreencastOwner, WorkspaceAddress};

pub(super) struct HyprlandBackend(Arc<HyprlandService>);

impl HyprlandBackend {
    pub(super) const CAPABILITIES: Capabilities = Capabilities {
        window_geometry: true,
        layouts: &["dwindle", "master", "scrolling", "monocle"],
    };

    pub(super) async fn new() -> anyhow::Result<Self> {
        Ok(Self(HyprlandService::new().await?))
    }

    pub(super) fn windows(&self) -> Vec<Window> {
        let monitors: HashMap<_, _> = self
            .0
            .monitors
            .get()
            .iter()
            .map(|m| (m.id.get(), m.name.get()))
            .collect();

        self.0
            .clients
            .get()
            .iter()
            .map(|client| {
                let at = client.at.get();
                let size = client.size.get();
                Window {
                    id: window_id(&client.address.get()),
                    toplevel_id: None,
                    app_id: client.class.get(),
                    title: client.title.get(),
                    pid: Some(client.pid.get()),
                    workspaces: vec![workspace_id(&client.workspace.get().address)],
                    output: monitors.get(&client.monitor.get()).cloned(),
                    geometry: Some(Rect {
                        x: at.x,
                        y: at.y,
                        width: size.width,
                        height: size.height,
                    }),
                    hidden: !client.mapped.get() || client.hidden.get(),
                    focus_rank: client.focus_history_id.get(),
                }
            })
            .collect()
    }

    pub(super) fn workspaces(&self) -> Vec<Workspace> {
        self.0
            .workspaces
            .get()
            .iter()
            .map(|w| to_workspace(w))
            .collect()
    }

    pub(super) fn outputs(&self) -> Vec<Output> {
        self.0
            .monitors
            .get()
            .iter()
            .map(|monitor| Output {
                name: monitor.name.get(),
                x: monitor.x.get(),
                y: monitor.y.get(),
                width: monitor.width.get() as i32,
                height: monitor.height.get() as i32,
                scale: monitor.scale.get() as f64,
                focused: monitor.focused.get(),
                active_workspaces: vec![workspace_id(&monitor.active_workspace.get().address)],
            })
            .collect()
    }

    pub(super) async fn focused_workspace(&self) -> Option<Workspace> {
        self.0.active_workspace().await.map(|w| to_workspace(&w))
    }

    pub(super) async fn focused_window(&self) -> Option<WindowId> {
        self.0
            .active_window()
            .await
            .map(|client| window_id(&client.address.get()))
    }

    pub(super) fn events(&self) -> BoxStream<'_, CompositorEvent> {
        self.0
            .events()
            .filter_map(|event| ready(to_event(event)))
            .boxed()
    }

    /// Hyprland only reports captures starting and stopping, so one that was
    /// already running when the shell started isn't known about.
    pub(super) fn watch_screencasts(&self) -> BoxStream<'_, Vec<String>> {
        let mut captures = Captures::default();
        self.0
            .events()
            .filter_map(move |event| {
                // The older `Screencast` event is sent as well, for the same capture.
                let HyprlandEvent::ScreencastV2 { state, owner, name } = event else {
                    return ready(None);
                };
                if state {
                    captures.start(owner, name);
                } else {
                    captures.stop(owner, &name);
                }
                ready(Some(captures.names()))
            })
            .boxed()
    }

    pub(super) fn watch_windows(&self) -> BoxStream<'static, ()> {
        self.0.clients.watch().map(|_| ()).boxed()
    }

    pub(super) fn watch_layout(&self, workspace: &WorkspaceId) -> Option<BoxStream<'static, ()>> {
        self.0
            .workspaces
            .get()
            .iter()
            .find(|w| w.address.get().as_str() == workspace.0)
            .map(|w| w.tiled_layout.watch().map(|_| ()).boxed())
    }

    pub(super) async fn focus_window(&self, window: &WindowId) -> anyhow::Result<()> {
        self.dispatch(&format!(
            "hl.dsp.focus({{ window = \"address:0x{}\" }})",
            window.0
        ))
        .await
    }

    pub(super) async fn close_window(&self, window: &WindowId) -> anyhow::Result<()> {
        self.dispatch(&format!(
            "hl.dsp.window.close({{ window = \"address:0x{}\" }})",
            window.0
        ))
        .await
    }

    pub(super) async fn move_focused_window_to(
        &self,
        workspace: &WorkspaceId,
    ) -> anyhow::Result<()> {
        self.dispatch(&format!(
            "hl.dsp.window.move({{ workspace = \"{workspace}\" }})"
        ))
        .await
    }

    pub(super) async fn focus_workspace(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        self.dispatch(&format!("hl.dsp.focus({{ workspace = \"{workspace}\" }})"))
            .await
    }

    pub(super) async fn focus_previous_workspace(&self) -> anyhow::Result<()> {
        self.dispatch("hl.dsp.focus({ workspace = \"r-1\" })").await
    }

    pub(super) async fn focus_next_workspace(&self) -> anyhow::Result<()> {
        self.dispatch("hl.dsp.focus({ workspace = \"r+1\" })").await
    }

    pub(super) async fn set_layout(
        &self,
        workspace: &WorkspaceId,
        layout: &str,
    ) -> anyhow::Result<()> {
        self.0
            .eval(&format!(
                "hl.workspace_rule({{ workspace = \"{workspace}\", layout = \"{layout}\"}})"
            ))
            .await?;
        Ok(())
    }

    /// Ends the session, unless stopping the systemd user manager does. Returns
    /// whether it did.
    pub(super) async fn exit(&self) -> anyhow::Result<bool> {
        let by_systemd = match command_socket() {
            Some(socket) => run_by_systemd(&socket).await,
            None => None,
        };
        // If it isn't known, leave it to systemd.
        if by_systemd.unwrap_or(true) {
            return Ok(false);
        }
        self.dispatch("hl.dsp.exit()").await?;
        Ok(true)
    }

    async fn dispatch(&self, command: &str) -> anyhow::Result<()> {
        self.0.dispatch(command).await?;
        Ok(())
    }
}

fn command_socket() -> Option<PathBuf> {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")?;
    let instance = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?;
    let dir = PathBuf::from(runtime_dir).join("hypr").join(instance);
    Some(dir.join(".socket.sock"))
}

fn window_id(address: &Address) -> WindowId {
    WindowId(address.to_string())
}

fn workspace_id(address: &WorkspaceAddress) -> WorkspaceId {
    WorkspaceId(address.to_string())
}

fn to_workspace(workspace: &wayle_hyprland::Workspace) -> Workspace {
    let name = workspace.name.get();
    let label = workspace.address.get().to_string();
    Workspace {
        id: workspace_id(&workspace.address.get()),
        position: label.parse().ok(),
        label,
        special: name.starts_with("special:"),
        name,
        // Without an id the name isn't that of a real monitor.
        output: workspace.monitor_id.get().map(|_| workspace.monitor.get()),
        layout: Some(workspace.tiled_layout.get()),
        closes_when_left: workspace.windows.get() == 0 && !workspace.persistent.get(),
    }
}

fn to_event(event: HyprlandEvent) -> Option<CompositorEvent> {
    match event {
        HyprlandEvent::WorkspaceV2 { .. } => Some(CompositorEvent::ActiveWorkspaceChanged),
        HyprlandEvent::CreateWorkspaceV2 { .. }
        | HyprlandEvent::DestroyWorkspaceV2 { .. }
        | HyprlandEvent::MoveWorkspaceV2 { .. }
        | HyprlandEvent::RenameWorkspace { .. }
        | HyprlandEvent::ActiveSpecialV2 { .. }
        | HyprlandEvent::MonitorAddedV2 { .. }
        | HyprlandEvent::MonitorRemovedV2 { .. } => Some(CompositorEvent::WorkspacesChanged),
        // The address is empty when focus moves to nothing.
        HyprlandEvent::ActiveWindowV2 { address } => Some(CompositorEvent::FocusedWindowChanged(
            (!address.as_str().is_empty()).then(|| window_id(&address)),
        )),
        _ => None,
    }
}

/// The captures in progress, by what is being captured.
#[derive(Default)]
struct Captures(Vec<(ScreencastOwner, String)>);

impl Captures {
    fn start(&mut self, owner: ScreencastOwner, name: String) {
        self.0.push((owner, name));
    }

    fn stop(&mut self, owner: ScreencastOwner, name: &str) {
        // A window's title can change while it is captured. Fall back to any
        // capture of the same kind so the indicator doesn't get stuck on.
        let index = self
            .0
            .iter()
            .position(|(s, n)| *s == owner && n == name)
            .or_else(|| self.0.iter().position(|(s, _)| *s == owner));
        if let Some(index) = index {
            self.0.remove(index);
        }
    }

    fn names(&self) -> Vec<String> {
        self.0.iter().map(|(_, name)| name.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_moving_to_nothing_has_no_window() {
        let focused = |address: &str| {
            to_event(HyprlandEvent::ActiveWindowV2 {
                address: Address::new(address.into()),
            })
        };
        assert_eq!(
            focused(""),
            Some(CompositorEvent::FocusedWindowChanged(None))
        );
        assert_eq!(
            focused("0x5678abcd"),
            Some(CompositorEvent::FocusedWindowChanged(Some(WindowId(
                "5678abcd".into()
            ))))
        );
    }

    #[test]
    fn stays_active_until_every_capture_stops() {
        let mut captures = Captures::default();
        captures.start(ScreencastOwner::Monitor, "DP-1".into());
        captures.start(ScreencastOwner::Monitor, "DP-1".into());
        assert_eq!(captures.names(), ["DP-1", "DP-1"]);

        captures.stop(ScreencastOwner::Monitor, "DP-1");
        assert_eq!(captures.names(), ["DP-1"]);
        captures.stop(ScreencastOwner::Monitor, "DP-1");
        assert!(captures.names().is_empty());
    }

    #[test]
    fn a_renamed_window_still_stops() {
        let mut captures = Captures::default();
        captures.start(ScreencastOwner::Monitor, "DP-1".into());
        captures.start(ScreencastOwner::Window, "old title".into());
        captures.stop(ScreencastOwner::Window, "new title");
        assert_eq!(captures.names(), ["DP-1"]);
    }

    #[test]
    fn a_stop_without_a_start_is_ignored() {
        let mut captures = Captures::default();
        captures.stop(ScreencastOwner::Monitor, "DP-1");
        assert!(captures.names().is_empty());
    }
}
