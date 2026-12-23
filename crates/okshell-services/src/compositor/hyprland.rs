use super::{
    Capabilities, CompositorEvent, Output, Rect, ScreencastSource, Window, WindowId, Workspace,
    WorkspaceId,
};
use futures::StreamExt;
use futures::future::ready;
use futures::stream::BoxStream;
use std::collections::HashMap;
use std::sync::Arc;
use wayle_hyprland::{Address, HyprlandEvent, HyprlandService, ScreencastOwner, WorkspaceAddress};

pub(super) struct HyprlandBackend(Arc<HyprlandService>);

impl HyprlandBackend {
    pub(super) const CAPABILITIES: Capabilities = Capabilities {
        window_geometry: true,
        layouts: true,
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

    async fn dispatch(&self, command: &str) -> anyhow::Result<()> {
        self.0.dispatch(command).await?;
        Ok(())
    }
}

fn window_id(address: &Address) -> WindowId {
    WindowId(address.to_string())
}

fn workspace_id(address: &WorkspaceAddress) -> WorkspaceId {
    WorkspaceId(address.to_string())
}

fn to_workspace(workspace: &wayle_hyprland::Workspace) -> Workspace {
    let name = workspace.name.get();
    Workspace {
        id: workspace_id(&workspace.address.get()),
        special: name.starts_with("special:"),
        name,
        // Without an id the name isn't that of a real monitor.
        output: workspace.monitor_id.get().map(|_| workspace.monitor.get()),
        layout: Some(workspace.tiled_layout.get()),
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
        // The older `Screencast` event is sent as well, for the same capture.
        HyprlandEvent::ScreencastV2 { state, owner, name } => Some(CompositorEvent::Screencast {
            started: state,
            source: match owner {
                ScreencastOwner::Monitor => ScreencastSource::Output,
                ScreencastOwner::Window => ScreencastSource::Window,
                ScreencastOwner::Region => ScreencastSource::Region,
            },
            name,
        }),
        _ => None,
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
    fn only_the_newer_screencast_event_is_used() {
        let event = to_event(HyprlandEvent::ScreencastV2 {
            state: true,
            owner: ScreencastOwner::Monitor,
            name: "DP-1".into(),
        });
        assert_eq!(
            event,
            Some(CompositorEvent::Screencast {
                started: true,
                source: ScreencastSource::Output,
                name: "DP-1".into(),
            })
        );
    }
}
