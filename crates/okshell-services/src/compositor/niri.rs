//! niri, through its IPC socket. See the `niri_ipc` crate for the protocol.

use super::{Capabilities, CompositorEvent, Output, Window, WindowId, Workspace, WorkspaceId};
use anyhow::{Context, anyhow, bail};
use futures::StreamExt;
use futures::future::{BoxFuture, ready};
use futures::stream::BoxStream;
use niri_ipc::state::{EventStreamState, EventStreamStatePart};
use niri_ipc::{
    Action, CastTarget, Event, LogicalOutput, Reply, Request, Response, WorkspaceReferenceArg,
};
use std::cmp::Reverse;
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader, Lines};
use tokio::net::UnixStream;
use tokio::sync::{broadcast, watch};
use tokio_stream::wrappers::{BroadcastStream, WatchStream};
use tracing::{debug, warn};

trait Connection: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Connection for T {}

/// Opens a connection to niri. Tests replace the socket with a stand-in.
type Connect = Box<dyn Fn() -> BoxFuture<'static, io::Result<Box<dyn Connection>>> + Send + Sync>;

type EventLines = Lines<BufReader<Box<dyn Connection>>>;

pub(super) struct NiriBackend(Arc<Shared>);

struct Shared {
    connect: Connect,
    state: Mutex<State>,
    events: broadcast::Sender<CompositorEvent>,
    windows_changed: watch::Sender<()>,
    screencasts: watch::Sender<Vec<String>>,
}

#[derive(Default)]
struct State {
    niri: EventStreamState,
    /// Not part of niri's event stream, so queried separately.
    outputs: Vec<OutputInfo>,
}

struct OutputInfo {
    name: String,
    logical: LogicalOutput,
    /// Resolution in physical pixels.
    resolution: (i32, i32),
}

impl NiriBackend {
    pub(super) const CAPABILITIES: Capabilities = Capabilities {
        // niri only gives the position of some windows.
        window_geometry: false,
        // Every workspace scrolls.
        layouts: false,
    };

    /// Connects, and waits until niri has sent its current state.
    pub(super) async fn new(socket: &Path) -> anyhow::Result<Self> {
        let socket = socket.to_owned();
        Self::with_connection(Box::new(move || {
            let socket = socket.clone();
            Box::pin(async move {
                let stream = UnixStream::connect(socket).await?;
                Ok(Box::new(stream) as Box<dyn Connection>)
            })
        }))
        .await
    }

    async fn with_connection(connect: Connect) -> anyhow::Result<Self> {
        let shared = Arc::new(Shared {
            connect,
            state: Mutex::default(),
            events: broadcast::Sender::new(100),
            windows_changed: watch::Sender::new(()),
            screencasts: watch::Sender::new(Vec::new()),
        });

        let initialized = tokio::time::timeout(Duration::from_secs(5), async {
            let mut lines = open_event_stream(&shared.connect).await?;
            let (mut workspaces, mut windows) = (false, false);
            while !(workspaces && windows) {
                let line = lines
                    .next_line()
                    .await?
                    .context("niri closed the event stream")?;
                if let Some(event) = parse_event(&line) {
                    workspaces |= matches!(event, Event::WorkspacesChanged { .. });
                    windows |= matches!(event, Event::WindowsChanged { .. });
                    shared.handle(event).await;
                }
            }
            anyhow::Ok(lines)
        });
        let lines = initialized
            .await
            .context("niri didn't send its state in time")??;

        tokio::spawn(follow_events(shared.clone(), lines));
        Ok(Self(shared))
    }

    pub(super) fn windows(&self) -> Vec<Window> {
        self.0.state().windows()
    }

    pub(super) fn workspaces(&self) -> Vec<Workspace> {
        self.0.state().workspaces()
    }

    pub(super) fn outputs(&self) -> Vec<Output> {
        self.0.state().outputs()
    }

    pub(super) async fn focused_workspace(&self) -> Option<Workspace> {
        let state = self.0.state();
        let mut workspaces = state.niri.workspaces.workspaces.values();
        workspaces.find(|w| w.is_focused).map(to_workspace)
    }

    pub(super) async fn focused_window(&self) -> Option<WindowId> {
        self.0.state().focused_window()
    }

    pub(super) fn events(&self) -> BoxStream<'_, CompositorEvent> {
        BroadcastStream::new(self.0.events.subscribe())
            .filter_map(|event| ready(event.ok()))
            .boxed()
    }

    pub(super) fn watch_screencasts(&self) -> BoxStream<'_, Vec<String>> {
        WatchStream::new(self.0.screencasts.subscribe()).boxed()
    }

    pub(super) fn watch_windows(&self) -> BoxStream<'static, ()> {
        WatchStream::new(self.0.windows_changed.subscribe()).boxed()
    }

    pub(super) fn watch_layout(&self, _workspace: &WorkspaceId) -> Option<BoxStream<'static, ()>> {
        None
    }

    pub(super) async fn focus_window(&self, window: &WindowId) -> anyhow::Result<()> {
        let id = window.0.parse()?;
        self.act(Action::FocusWindow { id }).await
    }

    pub(super) async fn close_window(&self, window: &WindowId) -> anyhow::Result<()> {
        let id = Some(window.0.parse()?);
        self.act(Action::CloseWindow { id }).await
    }

    pub(super) async fn move_focused_window_to(
        &self,
        workspace: &WorkspaceId,
    ) -> anyhow::Result<()> {
        self.act(Action::MoveWindowToWorkspace {
            window_id: None,
            reference: reference(workspace)?,
            focus: true,
        })
        .await
    }

    pub(super) async fn focus_workspace(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        let reference = reference(workspace)?;
        self.act(Action::FocusWorkspace { reference }).await
    }

    pub(super) async fn focus_previous_workspace(&self) -> anyhow::Result<()> {
        self.act(Action::FocusWorkspaceUp {}).await
    }

    pub(super) async fn focus_next_workspace(&self) -> anyhow::Result<()> {
        self.act(Action::FocusWorkspaceDown {}).await
    }

    pub(super) async fn set_layout(
        &self,
        _workspace: &WorkspaceId,
        _layout: &str,
    ) -> anyhow::Result<()> {
        bail!("niri doesn't have layouts")
    }

    async fn act(&self, action: Action) -> anyhow::Result<()> {
        request(&self.0.connect, &Request::Action(action)).await?;
        Ok(())
    }
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Updates the state, then tells whoever is watching what changed.
    async fn handle(&self, event: Event) {
        let workspaces_changed = matches!(event, Event::WorkspacesChanged { .. });
        let workspace_activated = matches!(event, Event::WorkspaceActivated { .. });
        let casts_changed = matches!(
            event,
            Event::CastsChanged { .. }
                | Event::CastStartedOrChanged { .. }
                | Event::CastStopped { .. }
        );

        // There is no event for outputs. Workspaces move when one is added or
        // removed, and the config can change their scale and position.
        if workspaces_changed || matches!(event, Event::ConfigLoaded { .. }) {
            match query_outputs(&self.connect).await {
                Ok(outputs) => self.state().outputs = outputs,
                Err(e) => warn!(error = %e, "Failed to get the outputs from niri"),
            }
        }

        let (windows_changed, focus_changed, screencasts) = {
            let mut state = self.state();
            if !state.can_apply(&event) {
                debug!(?event, "Skipping a niri event about something unknown");
                return;
            }
            let apps = state.apps();
            let focused = state.focused_window();
            state.niri.apply(event);
            let focused_now = state.focused_window();
            (
                state.apps() != apps,
                (focused_now != focused).then_some(focused_now),
                casts_changed.then(|| state.screencasts()),
            )
        };

        if windows_changed {
            self.windows_changed.send_replace(());
        }
        if let Some(screencasts) = screencasts {
            self.screencasts.send_replace(screencasts);
        }
        // These only fail if nobody is listening.
        if workspaces_changed {
            let _ = self.events.send(CompositorEvent::WorkspacesChanged);
        }
        if workspaces_changed || workspace_activated {
            let _ = self.events.send(CompositorEvent::ActiveWorkspaceChanged);
        }
        if let Some(focused) = focus_changed {
            let _ = self
                .events
                .send(CompositorEvent::FocusedWindowChanged(focused));
        }
    }
}

impl State {
    /// `EventStreamState` panics on events about things it doesn't know, which
    /// can happen if an earlier event couldn't be parsed.
    fn can_apply(&self, event: &Event) -> bool {
        let windows = &self.niri.windows.windows;
        let workspaces = &self.niri.workspaces.workspaces;
        match event {
            Event::WorkspaceActivated { id, .. } => workspaces.contains_key(id),
            Event::WorkspaceActiveWindowChanged { workspace_id, .. } => {
                workspaces.contains_key(workspace_id)
            }
            Event::WindowClosed { id } => windows.contains_key(id),
            Event::WindowLayoutsChanged { changes } => {
                changes.iter().all(|(id, _)| windows.contains_key(id))
            }
            Event::KeyboardLayoutSwitched { .. } => {
                self.niri.keyboard_layouts.keyboard_layouts.is_some()
            }
            Event::CastStopped { stream_id } => self.niri.casts.casts.contains_key(stream_id),
            _ => true,
        }
    }

    fn windows(&self) -> Vec<Window> {
        let mut windows: Vec<_> = self.niri.windows.windows.values().collect();
        // Most recently focused first, never focused last.
        windows.sort_by_key(|w| {
            let focused = w.focus_timestamp.map(|t| (t.secs, t.nanos));
            (Reverse(focused), w.id)
        });

        windows
            .into_iter()
            .zip(0..)
            .map(|(window, focus_rank)| Window {
                id: window_id(window.id),
                app_id: window.app_id.clone().unwrap_or_default(),
                title: window.title.clone().unwrap_or_default(),
                pid: window.pid,
                workspaces: window.workspace_id.map(workspace_id).into_iter().collect(),
                output: window
                    .workspace_id
                    .and_then(|id| self.niri.workspaces.workspaces.get(&id))
                    .and_then(|workspace| workspace.output.clone()),
                geometry: None,
                hidden: false,
                focus_rank,
            })
            .collect()
    }

    fn workspaces(&self) -> Vec<Workspace> {
        let workspaces = self.niri.workspaces.workspaces.values();
        workspaces.map(to_workspace).collect()
    }

    fn outputs(&self) -> Vec<Output> {
        self.outputs
            .iter()
            .map(|output| {
                let workspaces: Vec<_> = self
                    .niri
                    .workspaces
                    .workspaces
                    .values()
                    .filter(|w| w.output.as_ref() == Some(&output.name))
                    .collect();
                Output {
                    name: output.name.clone(),
                    x: output.logical.x,
                    y: output.logical.y,
                    width: output.resolution.0,
                    height: output.resolution.1,
                    scale: output.logical.scale,
                    focused: workspaces.iter().any(|w| w.is_focused),
                    active_workspaces: workspaces
                        .iter()
                        .filter(|w| w.is_active)
                        .map(|w| workspace_id(w.id))
                        .collect(),
                }
            })
            .collect()
    }

    fn focused_window(&self) -> Option<WindowId> {
        let mut windows = self.niri.windows.windows.values();
        windows.find(|w| w.is_focused).map(|w| window_id(w.id))
    }

    /// The open windows and what app each belongs to.
    fn apps(&self) -> Vec<(u64, Option<String>)> {
        let windows = self.niri.windows.windows.values();
        let mut apps: Vec<_> = windows.map(|w| (w.id, w.app_id.clone())).collect();
        apps.sort();
        apps
    }

    fn screencasts(&self) -> Vec<String> {
        self.niri
            .casts
            .casts
            .values()
            .filter(|cast| cast.is_active)
            .map(|cast| match &cast.target {
                CastTarget::Output { name } => name.clone(),
                CastTarget::Window { id } => {
                    let window = self.niri.windows.windows.get(id);
                    window.and_then(|w| w.title.clone()).unwrap_or_default()
                }
                CastTarget::Nothing {} => String::new(),
            })
            .collect()
    }
}

fn window_id(id: u64) -> WindowId {
    WindowId(id.to_string())
}

fn workspace_id(id: u64) -> WorkspaceId {
    WorkspaceId(id.to_string())
}

fn reference(workspace: &WorkspaceId) -> anyhow::Result<WorkspaceReferenceArg> {
    Ok(WorkspaceReferenceArg::Id(workspace.0.parse()?))
}

fn to_workspace(workspace: &niri_ipc::Workspace) -> Workspace {
    let name = workspace
        .name
        .clone()
        .unwrap_or_else(|| workspace.idx.to_string());
    Workspace {
        id: workspace_id(workspace.id),
        label: name.clone(),
        name,
        position: Some(workspace.idx.into()),
        output: workspace.output.clone(),
        special: false,
        layout: None,
    }
}

async fn follow_events(shared: Arc<Shared>, mut lines: EventLines) {
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => {
                if let Some(event) = parse_event(&line) {
                    shared.handle(event).await;
                }
            }
            Ok(None) => {
                warn!("niri closed the event stream");
                return;
            }
            Err(e) => {
                warn!(error = %e, "Failed to read niri's event stream");
                return;
            }
        }
    }
}

/// `None` for events added in a newer niri than `niri_ipc` knows about.
fn parse_event(line: &str) -> Option<Event> {
    serde_json::from_str(line)
        .inspect_err(|e| debug!(error = %e, line, "Skipping an unknown niri event"))
        .ok()
}

async fn open_event_stream(connect: &Connect) -> anyhow::Result<EventLines> {
    let (_, lines) = send(connect, &Request::EventStream).await?;
    Ok(lines)
}

async fn query_outputs(connect: &Connect) -> anyhow::Result<Vec<OutputInfo>> {
    let Response::Outputs(outputs) = request(connect, &Request::Outputs).await? else {
        bail!("niri sent something other than its outputs");
    };
    let mut outputs: Vec<_> = outputs
        .into_values()
        .filter_map(|output| {
            // Outputs that are turned off have no logical size.
            let logical = output.logical?;
            let mode = output.current_mode.and_then(|i| output.modes.get(i));
            let resolution = match mode {
                Some(mode) => (mode.width.into(), mode.height.into()),
                None => (
                    (f64::from(logical.width) * logical.scale).round() as i32,
                    (f64::from(logical.height) * logical.scale).round() as i32,
                ),
            };
            Some(OutputInfo {
                name: output.name,
                logical,
                resolution,
            })
        })
        .collect();
    outputs.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(outputs)
}

async fn request(connect: &Connect, request: &Request) -> anyhow::Result<Response> {
    Ok(send(connect, request).await?.0)
}

/// Sends a request over a new connection. Returns the connection too, since
/// that is where events arrive after [`Request::EventStream`].
async fn send(connect: &Connect, request: &Request) -> anyhow::Result<(Response, EventLines)> {
    let mut stream = connect().await.context("Failed to connect to niri")?;
    let mut message = serde_json::to_string(request)?;
    message.push('\n');
    stream.write_all(message.as_bytes()).await?;

    let mut lines = BufReader::new(stream).lines();
    let reply = lines
        .next_line()
        .await?
        .context("niri closed the connection")?;
    let reply: Reply = serde_json::from_str(&reply)?;
    let response = reply.map_err(|e| anyhow!("niri refused the request: {e}"))?;
    Ok((response, lines))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use tokio::io::DuplexStream;
    use tokio::sync::mpsc;

    /// A stand-in for niri that sends the events it's given and records the
    /// actions it receives.
    struct FakeNiri {
        backend: NiriBackend,
        events: mpsc::UnboundedSender<Value>,
        actions: mpsc::UnboundedReceiver<Value>,
    }

    impl FakeNiri {
        async fn start() -> Self {
            let (events, events_rx) = mpsc::unbounded_channel();
            let (actions_tx, actions) = mpsc::unbounded_channel();
            let (connections, connections_rx) = mpsc::unbounded_channel();
            tokio::spawn(serve(connections_rx, events_rx, actions_tx));
            let connect: Connect = Box::new(move || {
                let (ours, theirs) = tokio::io::duplex(4096);
                connections.send(theirs).unwrap();
                Box::pin(ready(Ok(Box::new(ours) as Box<dyn Connection>)))
            });

            for event in [
                json!({"WorkspacesChanged": {"workspaces": [
                    workspace(70, 1, "DP-1", true),
                    workspace(71, 2, "DP-1", false),
                    workspace(90, 1, "DP-2", false),
                ]}}),
                json!({"WindowsChanged": {"windows": [
                    window(5, "firefox", 70, true, 10),
                    window(6, "foot", 90, false, 20),
                ]}}),
            ] {
                events.send(event).unwrap();
            }

            Self {
                backend: NiriBackend::with_connection(connect).await.unwrap(),
                events,
                actions,
            }
        }
    }

    async fn serve(
        mut connections: mpsc::UnboundedReceiver<DuplexStream>,
        mut events: mpsc::UnboundedReceiver<Value>,
        actions: mpsc::UnboundedSender<Value>,
    ) {
        // Keeps the event connection open.
        let mut stream = None;
        loop {
            tokio::select! {
                Some(connection) = connections.recv() => {
                    let mut connection = BufReader::new(connection);
                    let mut line = String::new();
                    connection.read_line(&mut line).await.unwrap();
                    let request: Value = serde_json::from_str(&line).unwrap();
                    let reply = if request == "Outputs" {
                        json!({"Ok": {"Outputs": {
                            "DP-1": output("DP-1", 0),
                            "DP-2": output("DP-2", 1280),
                        }}})
                    } else {
                        json!({"Ok": "Handled"})
                    };
                    write_line(connection.get_mut(), &reply).await;
                    if request == "EventStream" {
                        stream = Some(connection);
                    } else if let Some(action) = request.get("Action") {
                        actions.send(action.clone()).unwrap();
                    }
                }
                Some(event) = events.recv(), if stream.is_some() => {
                    write_line(stream.as_mut().unwrap().get_mut(), &event).await;
                }
                else => return,
            }
        }
    }

    async fn write_line(stream: &mut DuplexStream, value: &Value) {
        stream
            .write_all(format!("{value}\n").as_bytes())
            .await
            .unwrap();
    }

    fn workspace(id: u64, idx: u8, output: &str, active: bool) -> Value {
        json!({
            "id": id, "idx": idx, "name": null, "output": output,
            "is_urgent": false, "is_active": active || output == "DP-2",
            "is_focused": active, "active_window_id": null,
        })
    }

    fn window(id: u64, app_id: &str, workspace: u64, focused: bool, focused_at: u64) -> Value {
        json!({
            "id": id, "title": format!("{app_id} window"), "app_id": app_id, "pid": 1,
            "workspace_id": workspace, "is_focused": focused,
            "is_floating": false, "is_urgent": false,
            "layout": {
                "pos_in_scrolling_layout": [1, 1], "tile_size": [100.0, 100.0],
                "window_size": [100, 100], "tile_pos_in_workspace_view": null,
                "window_offset_in_tile": [0.0, 0.0],
            },
            "focus_timestamp": {"secs": focused_at, "nanos": 0},
        })
    }

    fn output(name: &str, x: i32) -> Value {
        json!({
            "name": name, "make": "", "model": "", "serial": null, "physical_size": null,
            "modes": [{
                "width": 2560, "height": 1440, "refresh_rate": 60000, "is_preferred": true,
            }],
            "current_mode": 0, "is_custom_mode": false,
            "vrr_supported": false, "vrr_enabled": false,
            "logical": {
                "x": x, "y": 0, "width": 1280, "height": 720,
                "scale": 2.0, "transform": "Normal",
            },
        })
    }

    fn cast(stream_id: u64, target: Value, active: bool) -> Value {
        json!({
            "stream_id": stream_id, "session_id": 1, "kind": "PipeWire", "target": target,
            "is_dynamic_target": false, "is_active": active, "pid": null, "pw_node_id": null,
        })
    }

    /// Awaits the next item, failing instead of hanging if there is none.
    async fn next<T>(stream: &mut BoxStream<'_, T>) -> T {
        tokio::time::timeout(Duration::from_secs(5), stream.next())
            .await
            .expect("timed out")
            .expect("stream ended")
    }

    #[tokio::test]
    async fn state_is_ready_once_connected() {
        let niri = FakeNiri::start().await;

        let mut workspaces = niri.backend.workspaces();
        workspaces.sort_by(Workspace::display_order);
        let shown: Vec<_> = workspaces
            .iter()
            .map(|w| {
                (
                    w.id.as_str(),
                    w.label.as_str(),
                    w.output.as_deref().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("70", "1", "DP-1"),
                ("71", "2", "DP-1"),
                ("90", "1", "DP-2")
            ]
        );
        assert_eq!(
            niri.backend.focused_workspace().await.unwrap().id,
            workspace_id(70)
        );

        let windows = niri.backend.windows();
        let recent = windows.iter().min_by_key(|w| w.focus_rank).unwrap();
        assert_eq!(recent.app_id, "foot");
        assert_eq!(recent.output.as_deref(), Some("DP-2"));
        assert_eq!(niri.backend.focused_window().await, Some(window_id(5)));

        let outputs = niri.backend.outputs();
        assert_eq!((outputs[0].width, outputs[0].scale), (2560, 2.0));
        assert_eq!(outputs[1].x, 1280);
        assert!(outputs[0].focused && !outputs[1].focused);
        assert_eq!(outputs[1].active_workspaces, [workspace_id(90)]);
    }

    #[tokio::test]
    async fn changes_are_reported_after_the_state_is_updated() {
        let niri = FakeNiri::start().await;
        let mut events = niri.backend.events();
        let mut windows = niri.backend.watch_windows();
        next(&mut windows).await;

        niri.events
            .send(json!({"WorkspaceActivated": {"id": 71, "focused": true}}))
            .unwrap();
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::ActiveWorkspaceChanged
        );
        assert_eq!(
            niri.backend.focused_workspace().await.unwrap().id,
            workspace_id(71)
        );

        niri.events
            .send(json!({"WindowOpenedOrChanged": {"window": window(7, "mpv", 71, true, 30)}}))
            .unwrap();
        next(&mut windows).await;
        assert_eq!(niri.backend.windows().len(), 3);
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::FocusedWindowChanged(Some(window_id(7)))
        );

        niri.events
            .send(json!({"WindowFocusChanged": {"id": null}}))
            .unwrap();
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::FocusedWindowChanged(None)
        );

        // The first workspace closes, so the second becomes number 1.
        niri.events
            .send(json!({"WorkspacesChanged": {"workspaces": [workspace(71, 1, "DP-1", true)]}}))
            .unwrap();
        assert_eq!(next(&mut events).await, CompositorEvent::WorkspacesChanged);
        assert_eq!(niri.backend.workspaces()[0].label, "1");
    }

    #[tokio::test]
    async fn unknown_events_are_skipped() {
        let niri = FakeNiri::start().await;
        let mut events = niri.backend.events();
        for event in [
            json!({"FromANewerNiri": {}}),
            json!({"WindowClosed": {"id": 999}}),
            json!({"WorkspaceActivated": {"id": 999, "focused": true}}),
            json!({"CastStopped": {"stream_id": 999}}),
            json!({"WindowFocusChanged": {"id": 6}}),
        ] {
            niri.events.send(event).unwrap();
        }
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::FocusedWindowChanged(Some(window_id(6)))
        );
    }

    #[tokio::test]
    async fn only_active_screencasts_are_reported() {
        let niri = FakeNiri::start().await;
        let mut screencasts = niri.backend.watch_screencasts();
        assert!(next(&mut screencasts).await.is_empty());

        let on_window = |active| cast(1, json!({"Window": {"id": 5}}), active);
        niri.events
            .send(json!({"CastsChanged": {"casts": [
                on_window(true),
                cast(2, json!({"Output": {"name": "DP-2"}}), false),
            ]}}))
            .unwrap();
        assert_eq!(next(&mut screencasts).await, ["firefox window"]);

        niri.events
            .send(json!({"CastStartedOrChanged": {"cast": on_window(false)}}))
            .unwrap();
        assert!(next(&mut screencasts).await.is_empty());
    }

    #[tokio::test]
    async fn actions_refer_to_ids() {
        let mut niri = FakeNiri::start().await;
        let backend = &niri.backend;
        backend.focus_window(&window_id(5)).await.unwrap();
        backend.close_window(&window_id(6)).await.unwrap();
        backend.focus_workspace(&workspace_id(71)).await.unwrap();
        backend
            .move_focused_window_to(&workspace_id(90))
            .await
            .unwrap();

        for expected in [
            json!({"FocusWindow": {"id": 5}}),
            json!({"CloseWindow": {"id": 6}}),
            json!({"FocusWorkspace": {"reference": {"Id": 71}}}),
            json!({"MoveWindowToWorkspace": {
                "window_id": null, "reference": {"Id": 90}, "focus": true,
            }}),
        ] {
            assert_eq!(niri.actions.recv().await, Some(expected));
        }
    }
}
