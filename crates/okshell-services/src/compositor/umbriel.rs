//! Umbriel, through its IPC socket. See <https://docs.noctalia.dev/umbriel/ipc/>.
//!
//! Each event is a full snapshot of what changed, so the state is replaced
//! rather than updated.

use super::socket::{Connect, ReplyLines, connect_to, send_line};
use super::{
    Capabilities, CompositorEvent, Output, Rect, Window, WindowId, Workspace, WorkspaceId,
};
use anyhow::{Context, bail};
use futures::StreamExt;
use futures::future::ready;
use futures::stream::BoxStream;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::sync::{broadcast, watch};
use tokio_stream::wrappers::{BroadcastStream, WatchStream};
use tracing::{debug, warn};

const RECONNECT_DELAY: Duration = Duration::from_secs(1);

pub(super) struct UmbrielBackend(Arc<Shared>);

struct Shared {
    connect: Connect,
    state: Mutex<State>,
    events: broadcast::Sender<CompositorEvent>,
    windows_changed: watch::Sender<()>,
    layouts: watch::Sender<HashMap<WorkspaceId, String>>,
}

#[derive(Default)]
struct State {
    windows: Vec<WindowEntry>,
    workspaces: Vec<WorkspaceEntry>,
    outputs: Vec<OutputEntry>,
    /// Ids of the windows that have had focus, the most recent first. Umbriel
    /// only says which window has focus now.
    focus_history: Vec<String>,
}

#[derive(Deserialize)]
#[serde(tag = "event", content = "data", rename_all = "snake_case")]
enum Event {
    Windows(Vec<WindowEntry>),
    Workspaces(Vec<WorkspaceEntry>),
    Outputs(Vec<OutputEntry>),
}

#[derive(Deserialize)]
struct WindowEntry {
    id: String,
    app_id: String,
    title: String,
    /// -1 if it isn't known.
    pid: i32,
    /// Empty while the window is in a scratchpad.
    workspace: String,
    output: String,
    /// Has the keyboard. `focused` is about its workspace instead.
    active: bool,
    /// On a workspace being shown, and not minimized or covered.
    visible: bool,
    minimized: bool,
    tab_hidden: bool,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[derive(Deserialize)]
struct WorkspaceEntry {
    id: String,
    name: String,
    /// Position on its output, from 1. `None` while it isn't on one.
    index: Option<u32>,
    output: Option<String>,
    /// Shown on its output.
    active: bool,
    focused: bool,
    layout: String,
}

#[derive(Deserialize, PartialEq)]
struct OutputEntry {
    name: String,
    enabled: bool,
    position: Position,
    logical_size: Size,
    scale: f64,
    modes: Vec<Mode>,
}

#[derive(Deserialize, PartialEq)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Deserialize, PartialEq)]
struct Size {
    width: i32,
    height: i32,
}

#[derive(Deserialize, PartialEq)]
struct Mode {
    width: i32,
    height: i32,
    current: bool,
}

/// `{"ok": ...}` or `{"err": "..."}`.
#[derive(Deserialize)]
struct Reply {
    err: Option<String>,
}

impl UmbrielBackend {
    pub(super) const CAPABILITIES: Capabilities = Capabilities {
        window_geometry: true,
        layouts: &["dwindle", "master", "scrolling", "stacking"],
    };

    /// Connects, and waits until Umbriel has sent its current state.
    pub(super) async fn new(socket: &Path) -> anyhow::Result<Self> {
        Self::with_connection(connect_to(socket)).await
    }

    async fn with_connection(connect: Connect) -> anyhow::Result<Self> {
        let shared = Arc::new(Shared {
            connect,
            state: Mutex::default(),
            events: broadcast::Sender::new(100),
            windows_changed: watch::Sender::new(()),
            layouts: watch::Sender::default(),
        });

        let initialized = tokio::time::timeout(Duration::from_secs(5), async {
            let mut lines = subscribe(&shared.connect).await?;
            let (mut windows, mut workspaces, mut outputs) = (false, false, false);
            while !(windows && workspaces && outputs) {
                let line = lines
                    .next_line()
                    .await?
                    .context("Umbriel closed the event stream")?;
                let event = parse_event(&line)?;
                match event {
                    Event::Windows(_) => windows = true,
                    Event::Workspaces(_) => workspaces = true,
                    Event::Outputs(_) => outputs = true,
                }
                shared.handle(event);
            }
            anyhow::Ok(lines)
        });
        let lines = initialized
            .await
            .context("Umbriel didn't send its state in time")??;

        tokio::spawn(follow_events(shared.clone(), lines));
        Ok(Self(shared))
    }

    pub(super) fn windows(&self) -> Vec<Window> {
        self.0.state().windows()
    }

    pub(super) fn workspaces(&self) -> Vec<Workspace> {
        let state = self.0.state();
        state.workspaces.iter().map(to_workspace).collect()
    }

    pub(super) fn outputs(&self) -> Vec<Output> {
        self.0.state().outputs()
    }

    pub(super) async fn focused_workspace(&self) -> Option<Workspace> {
        let state = self.0.state();
        let focused = state.workspaces.iter().find(|w| w.focused);
        focused.map(to_workspace)
    }

    pub(super) async fn focused_window(&self) -> Option<WindowId> {
        self.0.state().focused_window()
    }

    pub(super) fn events(&self) -> BoxStream<'_, CompositorEvent> {
        BroadcastStream::new(self.0.events.subscribe())
            .filter_map(|event| ready(event.ok()))
            .boxed()
    }

    /// Umbriel doesn't say when something is being captured. Its `screencast`
    /// event is only about changing what an ongoing capture shows.
    pub(super) fn watch_screencasts(&self) -> BoxStream<'_, Vec<String>> {
        futures::stream::pending().boxed()
    }

    pub(super) fn watch_windows(&self) -> BoxStream<'static, ()> {
        WatchStream::new(self.0.windows_changed.subscribe()).boxed()
    }

    pub(super) fn watch_layout(&self, workspace: &WorkspaceId) -> Option<BoxStream<'static, ()>> {
        let layouts = self.0.layouts.subscribe();
        if !layouts.borrow().contains_key(workspace) {
            return None;
        }

        let workspace = workspace.clone();
        let mut last = None;
        let changes = WatchStream::new(layouts).filter_map(move |layouts| {
            let layout = layouts.get(&workspace).cloned();
            let changed = layout != last;
            last = layout;
            ready(changed.then_some(()))
        });
        Some(changes.boxed())
    }

    pub(super) async fn focus_window(&self, window: &WindowId) -> anyhow::Result<()> {
        self.act("window-focus", json!({"window": window.0})).await
    }

    pub(super) async fn close_window(&self, window: &WindowId) -> anyhow::Result<()> {
        self.act("window-close", json!({"window": window.0})).await
    }

    pub(super) async fn move_focused_window_to(
        &self,
        workspace: &WorkspaceId,
    ) -> anyhow::Result<()> {
        let destination = self.0.state().position_of(workspace)?;
        self.act("window-move-to-workspace", destination).await
    }

    pub(super) async fn focus_workspace(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        let destination = self.0.state().position_of(workspace)?;
        self.act("workspace-switch", destination).await
    }

    pub(super) async fn focus_previous_workspace(&self) -> anyhow::Result<()> {
        self.act("workspace-previous", json!({})).await
    }

    pub(super) async fn focus_next_workspace(&self) -> anyhow::Result<()> {
        self.act("workspace-next", json!({})).await
    }

    pub(super) async fn set_layout(
        &self,
        workspace: &WorkspaceId,
        layout: &str,
    ) -> anyhow::Result<()> {
        // Umbriel only changes the layout of the focused workspace.
        let focused = self.0.state().workspace(workspace)?.focused;
        if !focused {
            self.focus_workspace(workspace).await?;
        }
        self.act("workspace-set-layout", json!({"layout": layout}))
            .await
    }

    async fn act(&self, action: &str, mut arguments: Value) -> anyhow::Result<()> {
        arguments["cmd"] = "action".into();
        arguments["action"] = action.into();
        self.request(&arguments).await
    }

    async fn request(&self, request: &Value) -> anyhow::Result<()> {
        let mut lines = send_line(&self.0.connect, request).await?;
        let reply = lines
            .next_line()
            .await?
            .context("Umbriel closed the connection")?;
        match serde_json::from_str::<Reply>(&reply)?.err {
            None => Ok(()),
            Some(e) => bail!("Umbriel refused the request: {e}"),
        }
    }
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Updates the state, then tells whoever is watching what changed.
    fn handle(&self, event: Event) {
        match event {
            Event::Windows(windows) => self.set_windows(windows),
            Event::Workspaces(workspaces) => self.set_workspaces(workspaces),
            Event::Outputs(outputs) => {
                let changed = {
                    let mut state = self.state();
                    let changed = state.outputs != outputs;
                    state.outputs = outputs;
                    changed
                };
                if changed {
                    self.send(CompositorEvent::WorkspacesChanged);
                }
            }
        }
    }

    fn set_windows(&self, windows: Vec<WindowEntry>) {
        let (windows_changed, focus_changed) = {
            let mut state = self.state();
            let apps = state.apps();
            let focused = state.focused_window();
            state.windows = windows;
            state.update_focus_history();
            let focused_now = state.focused_window();
            (
                state.apps() != apps,
                (focused_now != focused).then_some(focused_now),
            )
        };

        if windows_changed {
            self.windows_changed.send_replace(());
        }
        if let Some(focused) = focus_changed {
            self.send(CompositorEvent::FocusedWindowChanged(focused));
        }
    }

    fn set_workspaces(&self, workspaces: Vec<WorkspaceEntry>) {
        let (workspaces_changed, active_changed, layouts) = {
            let mut state = self.state();
            let places = state.workspace_places();
            let active = state.active_workspaces();
            state.workspaces = workspaces;
            let layouts: HashMap<_, _> = state
                .workspaces
                .iter()
                .map(|w| (WorkspaceId(w.id.clone()), w.layout.clone()))
                .collect();
            (
                state.workspace_places() != places,
                state.active_workspaces() != active,
                layouts,
            )
        };

        self.layouts.send_if_modified(|current| {
            let changed = *current != layouts;
            *current = layouts;
            changed
        });
        if workspaces_changed {
            self.send(CompositorEvent::WorkspacesChanged);
        }
        if workspaces_changed || active_changed {
            self.send(CompositorEvent::ActiveWorkspaceChanged);
        }
    }

    fn send(&self, event: CompositorEvent) {
        // This only fails if nobody is listening.
        let _ = self.events.send(event);
    }
}

impl State {
    fn windows(&self) -> Vec<Window> {
        self.windows
            .iter()
            .map(|window| {
                // `visible` is also false for windows on other workspaces, which
                // aren't hidden, only covered ones on this workspace are.
                let on_active_workspace = self
                    .workspaces
                    .iter()
                    .any(|w| w.active && w.id == window.workspace);
                let focus_rank = self
                    .focus_history
                    .iter()
                    .position(|id| *id == window.id)
                    .unwrap_or(self.focus_history.len());
                Window {
                    id: WindowId(window.id.clone()),
                    toplevel_id: Some(window.id.clone()),
                    app_id: window.app_id.clone(),
                    title: window.title.clone(),
                    pid: (window.pid > 0).then_some(window.pid),
                    workspaces: non_empty(&window.workspace)
                        .map(WorkspaceId)
                        .into_iter()
                        .collect(),
                    output: non_empty(&window.output),
                    geometry: Some(Rect {
                        x: window.x,
                        y: window.y,
                        width: window.w,
                        height: window.h,
                    }),
                    hidden: window.minimized
                        || window.tab_hidden
                        || (on_active_workspace && !window.visible),
                    focus_rank: focus_rank as i32,
                }
            })
            .collect()
    }

    fn outputs(&self) -> Vec<Output> {
        self.outputs
            .iter()
            .filter(|output| output.enabled)
            .map(|output| {
                let active: Vec<_> = self
                    .workspaces
                    .iter()
                    .filter(|w| w.active && w.output.as_ref() == Some(&output.name))
                    .collect();
                let (width, height) = match output.modes.iter().find(|mode| mode.current) {
                    Some(mode) => (mode.width, mode.height),
                    None => (
                        (f64::from(output.logical_size.width) * output.scale).round() as i32,
                        (f64::from(output.logical_size.height) * output.scale).round() as i32,
                    ),
                };
                Output {
                    name: output.name.clone(),
                    x: output.position.x,
                    y: output.position.y,
                    width,
                    height,
                    scale: output.scale,
                    focused: active.iter().any(|w| w.focused),
                    active_workspaces: active.iter().map(|w| WorkspaceId(w.id.clone())).collect(),
                }
            })
            .collect()
    }

    fn workspace(&self, id: &WorkspaceId) -> anyhow::Result<&WorkspaceEntry> {
        self.workspaces
            .iter()
            .find(|w| w.id == id.0)
            .with_context(|| format!("workspace {id} is gone"))
    }

    /// Where a workspace is, as the arguments of an action. Actions don't take
    /// ids. Names only work for some workspaces, and switching to one by name
    /// can move it to another output, depending on the user's config.
    fn position_of(&self, id: &WorkspaceId) -> anyhow::Result<Value> {
        let workspace = self.workspace(id)?;
        let (Some(index), Some(output)) = (workspace.index, &workspace.output) else {
            bail!("workspace {id} isn't on an output");
        };
        Ok(json!({"workspace": index, "output": output}))
    }

    fn focused_window(&self) -> Option<WindowId> {
        let focused = self.windows.iter().find(|w| w.active);
        focused.map(|w| WindowId(w.id.clone()))
    }

    fn update_focus_history(&mut self) {
        let focused = self.focused_window();
        let windows = &self.windows;
        self.focus_history.retain(|id| {
            focused.as_ref().is_none_or(|focused| focused.0 != *id)
                && windows.iter().any(|w| w.id == *id)
        });
        if let Some(focused) = focused {
            self.focus_history.insert(0, focused.0);
        }
    }

    /// The open windows and what app each belongs to.
    fn apps(&self) -> Vec<(String, String)> {
        let windows = self.windows.iter();
        let mut apps: Vec<_> = windows.map(|w| (w.id.clone(), w.app_id.clone())).collect();
        apps.sort();
        apps
    }

    /// The workspaces, with their names and where each is.
    fn workspace_places(&self) -> Vec<(String, String, Option<u32>, Option<String>)> {
        self.workspaces
            .iter()
            .map(|w| (w.id.clone(), w.name.clone(), w.index, w.output.clone()))
            .collect()
    }

    /// The workspaces being shown, and whether each has focus.
    fn active_workspaces(&self) -> Vec<(String, bool)> {
        let active = self.workspaces.iter().filter(|w| w.active);
        active.map(|w| (w.id.clone(), w.focused)).collect()
    }
}

fn non_empty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

fn to_workspace(workspace: &WorkspaceEntry) -> Workspace {
    Workspace {
        id: WorkspaceId(workspace.id.clone()),
        name: workspace.name.clone(),
        label: workspace.name.clone(),
        position: workspace.index.map(Into::into),
        output: workspace.output.clone(),
        // Scratchpads aren't listed as workspaces.
        special: false,
        layout: Some(workspace.layout.clone()),
        closes_when_left: false,
    }
}

async fn follow_events(shared: Arc<Shared>, mut lines: ReplyLines) {
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => match parse_event(&line) {
                Ok(event) => shared.handle(event),
                Err(e) => debug!(error = %e, line, "Skipping an unknown Umbriel event"),
            },
            // Umbriel disconnects clients that fall behind. The current state is
            // sent again after reconnecting, so nothing is lost.
            closed => {
                warn!(error = ?closed.err(), "Umbriel's event stream closed, reconnecting");
                tokio::time::sleep(RECONNECT_DELAY).await;
                lines = match subscribe(&shared.connect).await {
                    Ok(lines) => lines,
                    Err(e) => {
                        warn!(error = %e, "Failed to reconnect to Umbriel");
                        return;
                    }
                };
            }
        }
    }
}

fn parse_event(line: &str) -> anyhow::Result<Event> {
    if let Ok(Reply { err: Some(e) }) = serde_json::from_str(line) {
        bail!("Umbriel refused the request: {e}");
    }
    serde_json::from_str(line).context("Umbriel sent an event that can't be read")
}

/// Umbriel replies with the current state of each, then sends changes.
async fn subscribe(connect: &Connect) -> anyhow::Result<ReplyLines> {
    let events = ["windows", "workspaces", "outputs"];
    send_line(connect, &json!({"cmd": "subscribe", "events": events})).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compositor::socket::Connection;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream};
    use tokio::sync::mpsc;

    /// A stand-in for Umbriel that sends the events it's given and records the
    /// requests it receives. `None` closes the event stream.
    struct FakeUmbriel {
        backend: UmbrielBackend,
        events: mpsc::UnboundedSender<Option<Value>>,
        requests: mpsc::UnboundedReceiver<Value>,
    }

    impl FakeUmbriel {
        async fn start() -> Self {
            let (events, events_rx) = mpsc::unbounded_channel();
            let (requests_tx, requests) = mpsc::unbounded_channel();
            let (connections, connections_rx) = mpsc::unbounded_channel();
            tokio::spawn(serve(connections_rx, events_rx, requests_tx));
            let connect: Connect = Box::new(move || {
                let (ours, theirs) = tokio::io::duplex(4096);
                connections.send(theirs).unwrap();
                Box::pin(ready(Ok(Box::new(ours) as Box<dyn Connection>)))
            });

            for event in [
                windows(&[
                    ("w1", "firefox", "ws-1", true),
                    ("w2", "foot", "ws-3", false),
                ]),
                workspaces("ws-1", "scrolling"),
                outputs(1.5),
            ] {
                events.send(Some(event)).unwrap();
            }

            Self {
                backend: UmbrielBackend::with_connection(connect).await.unwrap(),
                events,
                requests,
            }
        }

        fn send(&self, event: Value) {
            self.events.send(Some(event)).unwrap();
        }
    }

    async fn serve(
        mut connections: mpsc::UnboundedReceiver<DuplexStream>,
        mut events: mpsc::UnboundedReceiver<Option<Value>>,
        requests: mpsc::UnboundedSender<Value>,
    ) {
        let mut stream: Option<BufReader<DuplexStream>> = None;
        loop {
            tokio::select! {
                Some(connection) = connections.recv() => {
                    let mut connection = BufReader::new(connection);
                    let mut line = String::new();
                    connection.read_line(&mut line).await.unwrap();
                    let request: Value = serde_json::from_str(&line).unwrap();
                    if request["cmd"] == "subscribe" {
                        stream = Some(connection);
                        continue;
                    }
                    let reply = if request["window"] == "gone" {
                        json!({"err": "no such window"})
                    } else {
                        json!({"ok": null})
                    };
                    write_line(connection.get_mut(), &reply).await;
                    requests.send(request).unwrap();
                }
                Some(event) = events.recv(), if stream.is_some() => match event {
                    Some(event) => write_line(stream.as_mut().unwrap().get_mut(), &event).await,
                    None => stream = None,
                },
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

    fn windows(windows: &[(&str, &str, &str, bool)]) -> Value {
        let windows: Vec<_> = windows
            .iter()
            .map(|(id, app_id, workspace, active)| {
                json!({
                    "id": id, "workspace": workspace, "scratchpad": "", "active": active,
                    "app_id": app_id, "title": format!("{app_id} window"), "xdg_tag": "",
                    "content_type": "none", "floating": false, "title_bar": false,
                    "fullscreen": false, "windowed_fullscreen": false, "maximized": false,
                    "maximized_to_edges": false, "pinned": false, "visible": *workspace != "ws-2",
                    "output": if *workspace == "ws-3" { "DP-2" } else { "DP-1" }, "parent": "",
                    "column": 0, "row": 0, "tabbed": false, "tab_index": -1, "tab_hidden": false,
                    "minimizable": false, "minimized": false, "region": null, "focused": true,
                    "urgent": false, "xwayland": false, "pid": -1,
                    "x": 10, "y": 20, "w": 300, "h": 400,
                })
            })
            .collect();
        json!({"event": "windows", "data": windows})
    }

    /// Two workspaces on DP-1, one on DP-2, and one that isn't on an output.
    fn workspaces(focused: &str, layout: &str) -> Value {
        let workspace = |id: &str, name: &str, named: bool, place: Option<(u32, &str)>| {
            json!({
                "id": id, "name": name, "named": named, "persistent": false, "home_output": null,
                "index": place.map(|p| p.0), "output": place.map(|p| p.1),
                "active": id == focused || id == "ws-3", "previous": false,
                "focused": id == focused, "occupied": true, "window_count": 1,
                "focused_window": "", "urgent": false, "layout": layout, "layout_override": false,
            })
        };
        json!({"event": "workspaces", "data": [
            workspace("ws-1", "1", false, Some((1, "DP-1"))),
            workspace("ws-2", "2", false, Some((2, "DP-1"))),
            workspace("ws-3", "chat", true, Some((1, "DP-2"))),
            workspace("ws-4", "music", true, None),
        ]})
    }

    fn outputs(scale: f64) -> Value {
        let output = |name: &str, x: i32, enabled: bool, modes: Value| {
            json!({
                "name": name, "description": "", "make": "", "model": "", "serial": "",
                "enabled": enabled, "powered": enabled, "focused": x == 0,
                "active_workspace": "", "position": {"x": x, "y": 0},
                "logical_size": {"width": 1280, "height": 720},
                "transform": "normal", "scale": scale, "adaptive_sync": null, "modes": modes,
            })
        };
        let mode = |width, current| {
            json!({
                "width": width, "height": 1080, "refresh_mhz": 60000,
                "preferred": true, "current": current,
            })
        };
        json!({"event": "outputs", "data": [
            output("DP-1", 0, true, json!([mode(800, false), mode(1920, true)])),
            output("DP-2", 1280, true, json!([])),
            output("DP-3", 0, false, json!([mode(1920, false)])),
        ]})
    }

    fn window_id(id: &str) -> WindowId {
        WindowId(id.into())
    }

    fn workspace_id(id: &str) -> WorkspaceId {
        WorkspaceId(id.into())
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
        let umbriel = FakeUmbriel::start().await;
        let backend = &umbriel.backend;

        let workspaces = backend.workspaces();
        assert_eq!(workspaces.len(), 4);
        assert_eq!(workspaces[1].position, Some(2));
        assert_eq!(workspaces[2].label, "chat");
        assert_eq!(workspaces[2].output.as_deref(), Some("DP-2"));
        assert_eq!(workspaces[3].output, None);
        assert_eq!(
            backend.focused_workspace().await.unwrap().id,
            workspace_id("ws-1")
        );

        let windows = backend.windows();
        assert_eq!(windows[0].pid, None);
        assert_eq!(windows[0].workspaces, [workspace_id("ws-1")]);
        assert_eq!(
            windows[0].geometry,
            Some(Rect {
                x: 10,
                y: 20,
                width: 300,
                height: 400
            })
        );
        assert_eq!(backend.focused_window().await, Some(window_id("w1")));

        // DP-3 is turned off.
        let outputs = backend.outputs();
        assert_eq!(outputs.len(), 2);
        assert_eq!((outputs[0].width, outputs[0].height), (1920, 1080));
        assert_eq!((outputs[1].width, outputs[1].height), (1920, 1080));
        assert!(outputs[0].focused && !outputs[1].focused);
        assert_eq!(outputs[1].active_workspaces, [workspace_id("ws-3")]);
    }

    #[tokio::test]
    async fn changes_are_reported_after_the_state_is_updated() {
        let umbriel = FakeUmbriel::start().await;
        let backend = &umbriel.backend;
        let mut events = backend.events();
        let mut opened = backend.watch_windows();
        next(&mut opened).await;

        umbriel.send(workspaces("ws-2", "scrolling"));
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::ActiveWorkspaceChanged
        );
        assert_eq!(
            backend.focused_workspace().await.unwrap().id,
            workspace_id("ws-2")
        );

        umbriel.send(windows(&[
            ("w1", "firefox", "ws-1", false),
            ("w3", "mpv", "ws-2", true),
        ]));
        next(&mut opened).await;
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::FocusedWindowChanged(Some(window_id("w3")))
        );

        umbriel.send(outputs(1.0));
        assert_eq!(next(&mut events).await, CompositorEvent::WorkspacesChanged);
    }

    #[tokio::test]
    async fn windows_are_ranked_by_when_they_had_focus() {
        let umbriel = FakeUmbriel::start().await;
        let mut events = umbriel.backend.events();
        let order = |windows: Vec<Window>| {
            let mut windows = windows;
            windows.sort_by_key(|w| w.focus_rank);
            windows.into_iter().map(|w| w.id.0).collect::<Vec<_>>()
        };
        let focused = |id: &str| {
            windows(&[
                ("w1", "firefox", "ws-1", id == "w1"),
                ("w2", "foot", "ws-3", id == "w2"),
                ("w3", "mpv", "ws-1", id == "w3"),
            ])
        };

        umbriel.send(focused("w3"));
        next(&mut events).await;
        umbriel.send(focused("w1"));
        next(&mut events).await;
        assert_eq!(order(umbriel.backend.windows()), ["w1", "w3", "w2"]);

        // Focus going to a panel doesn't change which window was last.
        umbriel.send(focused(""));
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::FocusedWindowChanged(None)
        );
        assert_eq!(order(umbriel.backend.windows()), ["w1", "w3", "w2"]);
    }

    #[tokio::test]
    async fn only_covered_windows_are_hidden() {
        let umbriel = FakeUmbriel::start().await;
        let mut opened = umbriel.backend.watch_windows();
        next(&mut opened).await;

        let mut event = windows(&[
            ("shown", "a", "ws-1", true),
            ("covered", "b", "ws-1", false),
            ("elsewhere", "c", "ws-2", false),
            ("minimized", "d", "ws-2", false),
        ]);
        event["data"][1]["visible"] = false.into();
        event["data"][3]["minimized"] = true.into();
        umbriel.send(event);
        next(&mut opened).await;

        let windows = umbriel.backend.windows();
        let hidden: Vec<_> = windows.iter().map(|w| w.hidden).collect();
        assert_eq!(hidden, [false, true, false, true]);
    }

    #[tokio::test]
    async fn layout_changes_are_not_workspace_changes() {
        let umbriel = FakeUmbriel::start().await;
        let backend = &umbriel.backend;
        assert!(backend.watch_layout(&workspace_id("gone")).is_none());
        let mut layout = backend.watch_layout(&workspace_id("ws-1")).unwrap();
        let mut events = backend.events();
        next(&mut layout).await;

        umbriel.send(workspaces("ws-1", "stacking"));
        next(&mut layout).await;
        assert_eq!(backend.workspaces()[0].layout.as_deref(), Some("stacking"));

        umbriel.send(workspaces("ws-2", "stacking"));
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::ActiveWorkspaceChanged
        );
    }

    #[tokio::test]
    async fn reconnects_when_disconnected() {
        let umbriel = FakeUmbriel::start().await;
        let mut events = umbriel.backend.events();
        umbriel.events.send(None).unwrap();
        umbriel.send(json!({"event": "from_a_newer_umbriel", "data": {}}));
        umbriel.send(workspaces("ws-2", "scrolling"));
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::ActiveWorkspaceChanged
        );
    }

    #[tokio::test]
    async fn requests_match_the_protocol() {
        let mut umbriel = FakeUmbriel::start().await;
        let backend = &umbriel.backend;
        backend.focus_window(&window_id("w1")).await.unwrap();
        backend.close_window(&window_id("w2")).await.unwrap();
        backend
            .focus_workspace(&workspace_id("ws-2"))
            .await
            .unwrap();
        for id in ["ws-2", "ws-3"] {
            backend
                .move_focused_window_to(&workspace_id(id))
                .await
                .unwrap();
        }
        backend
            .set_layout(&workspace_id("ws-1"), "master")
            .await
            .unwrap();
        // This one has to be focused first.
        backend
            .set_layout(&workspace_id("ws-3"), "dwindle")
            .await
            .unwrap();

        for expected in [
            json!({"cmd": "action", "action": "window-focus", "window": "w1"}),
            json!({"cmd": "action", "action": "window-close", "window": "w2"}),
            json!({
                "cmd": "action", "action": "workspace-switch",
                "workspace": 2, "output": "DP-1",
            }),
            json!({
                "cmd": "action", "action": "window-move-to-workspace",
                "workspace": 2, "output": "DP-1",
            }),
            json!({
                "cmd": "action", "action": "window-move-to-workspace",
                "workspace": 1, "output": "DP-2",
            }),
            json!({"cmd": "action", "action": "workspace-set-layout", "layout": "master"}),
            json!({
                "cmd": "action", "action": "workspace-switch",
                "workspace": 1, "output": "DP-2",
            }),
            json!({"cmd": "action", "action": "workspace-set-layout", "layout": "dwindle"}),
        ] {
            assert_eq!(umbriel.requests.recv().await, Some(expected));
        }

        assert!(backend.focus_window(&window_id("gone")).await.is_err());
        // It isn't on an output, so there's nowhere to show it.
        assert!(
            backend
                .focus_workspace(&workspace_id("ws-4"))
                .await
                .is_err()
        );
    }
}
