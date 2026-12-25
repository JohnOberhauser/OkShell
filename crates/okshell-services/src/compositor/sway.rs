//! Sway, through its IPC socket. See `man 7 sway-ipc` for the protocol.
//!
//! Sway's events only describe part of what changed, so they're used as a sign
//! to read the whole state again.

use super::socket::{Connect, Connection, connect_to};
use super::{
    Capabilities, CompositorEvent, Output, Rect, Window, WindowId, Workspace, WorkspaceId,
};
use anyhow::{Context, bail, ensure};
use futures::StreamExt;
use futures::future::ready;
use futures::stream::BoxStream;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::{Notify, broadcast, watch};
use tokio_stream::wrappers::{BroadcastStream, WatchStream};
use tracing::warn;

const RECONNECT_DELAY: Duration = Duration::from_secs(1);

const MAGIC: &[u8; 6] = b"i3-ipc";
const RUN_COMMAND: u32 = 0;
const GET_WORKSPACES: u32 = 1;
const SUBSCRIBE: u32 = 2;
const GET_OUTPUTS: u32 = 3;
const GET_TREE: u32 = 4;

/// Holds the hidden scratchpad windows. Not a workspace that can be shown.
const SCRATCHPAD: &str = "__i3_scratch";

pub(super) struct SwayBackend(Arc<Shared>);

struct Shared {
    connect: Connect,
    /// Whether Sway stops along with the systemd user manager.
    run_by_systemd: bool,
    /// Held while reading the state, so an older one can't replace a newer one.
    refreshing: tokio::sync::Mutex<()>,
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
    /// Ids of the open windows, the most recently focused first. Sway only has
    /// the order within each container.
    focus_history: Vec<i64>,
}

struct WindowEntry {
    id: i64,
    app_id: String,
    title: String,
    pid: Option<i32>,
    /// `None` while the window is hidden in the scratchpad.
    workspace: Option<i64>,
    geometry: Rect,
    /// False if it's covered, or on a workspace that isn't being shown.
    visible: bool,
    focused: bool,
}

struct WorkspaceEntry {
    info: WorkspaceInfo,
    layout: String,
    /// A container whose parent has that layout. `None` if nothing is tiled.
    tiled: Option<i64>,
}

#[derive(Deserialize)]
struct WorkspaceInfo {
    id: i64,
    name: String,
    /// The number the name starts with, or -1.
    num: i64,
    output: String,
    /// Shown on its output.
    visible: bool,
    focused: bool,
}

#[derive(Clone, PartialEq, Deserialize)]
struct OutputEntry {
    name: String,
    /// Missing for outputs that aren't part of the desktop, such as VR headsets.
    #[serde(default)]
    active: bool,
    #[serde(default)]
    rect: NodeRect,
    #[serde(default)]
    scale: Option<f64>,
    #[serde(default)]
    current_mode: Option<Mode>,
}

#[derive(Clone, PartialEq, Deserialize)]
struct Mode {
    width: i32,
    height: i32,
}

#[derive(Clone, Copy, Default, PartialEq, Deserialize)]
struct NodeRect {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

/// An output, workspace, container or window in the tree.
#[derive(Deserialize)]
struct Node {
    id: i64,
    #[serde(rename = "type")]
    kind: String,
    name: Option<String>,
    #[serde(default)]
    layout: String,
    #[serde(default)]
    focused: bool,
    /// Without the title bar, but with the borders.
    rect: NodeRect,
    /// The window's contents, relative to `rect`.
    #[serde(default)]
    window_rect: NodeRect,
    #[serde(default)]
    nodes: Vec<Node>,
    #[serde(default)]
    floating_nodes: Vec<Node>,
    /// Ids of the children, the most recently focused first.
    #[serde(default)]
    focus: Vec<i64>,
    /// Only windows have one.
    pid: Option<i32>,
    app_id: Option<String>,
    #[serde(default)]
    visible: bool,
    /// Only X11 windows have them.
    window_properties: Option<WindowProperties>,
}

#[derive(Deserialize)]
struct WindowProperties {
    class: Option<String>,
}

#[derive(Deserialize)]
struct CommandResult {
    success: bool,
    error: Option<String>,
}

impl SwayBackend {
    pub(super) const CAPABILITIES: Capabilities = Capabilities {
        window_geometry: true,
        layouts: &["splith", "splitv", "tabbed", "stacking"],
    };

    /// Connects, and reads Sway's current state.
    pub(super) async fn new(socket: &Path) -> anyhow::Result<Self> {
        let run_by_systemd = match UnixStream::connect(socket).await?.peer_cred()?.pid() {
            Some(pid) => tokio::fs::read_to_string(format!("/proc/{pid}/cgroup"))
                .await
                .is_ok_and(|cgroup| in_user_manager(&cgroup)),
            None => false,
        };
        Self::with_connection(connect_to(socket), run_by_systemd).await
    }

    async fn with_connection(connect: Connect, run_by_systemd: bool) -> anyhow::Result<Self> {
        let shared = Arc::new(Shared {
            connect,
            run_by_systemd,
            refreshing: tokio::sync::Mutex::default(),
            state: Mutex::default(),
            events: broadcast::Sender::new(100),
            windows_changed: watch::Sender::new(()),
            layouts: watch::Sender::default(),
        });

        let initialized = tokio::time::timeout(Duration::from_secs(5), async {
            // Subscribing first means no change is missed in between.
            let stream = subscribe(&shared.connect).await?;
            shared.refresh().await?;
            anyhow::Ok(stream)
        });
        let stream = initialized
            .await
            .context("Sway didn't send its state in time")??;

        tokio::spawn(follow_events(shared.clone(), stream));
        Ok(Self(shared))
    }

    /// Reads the state again. Sway has no events for windows being resized or
    /// layouts changing, unless a key binding did it.
    pub(super) async fn refresh(&self) -> anyhow::Result<()> {
        self.0.refresh().await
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
        let focused = state.workspaces.iter().find(|w| w.info.focused);
        focused.map(to_workspace)
    }

    pub(super) async fn focused_window(&self) -> Option<WindowId> {
        self.0.state().focused_window().map(window_id)
    }

    pub(super) fn events(&self) -> BoxStream<'_, CompositorEvent> {
        BroadcastStream::new(self.0.events.subscribe())
            .filter_map(|event| ready(event.ok()))
            .boxed()
    }

    /// Sway doesn't say when something is being captured.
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
        self.run(&format!("[con_id={}] focus", window.0)).await
    }

    pub(super) async fn close_window(&self, window: &WindowId) -> anyhow::Result<()> {
        self.run(&format!("[con_id={}] kill", window.0)).await
    }

    pub(super) async fn move_focused_window_to(
        &self,
        workspace: &WorkspaceId,
    ) -> anyhow::Result<()> {
        let name = self.0.state().quoted_name(workspace)?;
        self.run(&format!(
            "move --no-auto-back-and-forth container to workspace {name}; {}",
            switch_to(&name)
        ))
        .await
    }

    pub(super) async fn focus_workspace(&self, workspace: &WorkspaceId) -> anyhow::Result<()> {
        let name = self.0.state().quoted_name(workspace)?;
        self.run(&switch_to(&name)).await
    }

    pub(super) async fn focus_previous_workspace(&self) -> anyhow::Result<()> {
        self.run("workspace prev_on_output").await
    }

    pub(super) async fn focus_next_workspace(&self) -> anyhow::Result<()> {
        self.run("workspace next_on_output").await
    }

    pub(super) async fn set_layout(
        &self,
        workspace: &WorkspaceId,
        layout: &str,
    ) -> anyhow::Result<()> {
        // What is tiled can have changed without an event.
        self.refresh().await?;
        let command = {
            let state = self.0.state();
            match state.workspace(workspace)?.tiled {
                // This changes the layout of the container's parent.
                Some(id) => format!("[con_id={id}] layout {layout}"),
                // Only the focused workspace can be changed without a window.
                None => {
                    let name = state.quoted_name(workspace)?;
                    format!("{}; layout {layout}", switch_to(&name))
                }
            }
        };
        self.run(&command).await?;
        self.refresh().await
    }

    /// Ends the session, unless stopping the systemd user manager does. Returns
    /// whether it did.
    pub(super) async fn exit(&self) -> anyhow::Result<bool> {
        if self.0.run_by_systemd {
            return Ok(false);
        }
        let mut stream = connect(&self.0.connect).await?;
        write_message(&mut stream, RUN_COMMAND, "exit").await?;
        // Sway ignores requests from clients that have already disconnected. It
        // can be gone before it replies, so this failing is fine.
        let _ = read_message(&mut stream).await;
        Ok(true)
    }

    async fn run(&self, command: &str) -> anyhow::Result<()> {
        let mut stream = connect(&self.0.connect).await?;
        let results: Vec<CommandResult> = request(&mut stream, RUN_COMMAND, command).await?;
        match results.into_iter().find(|result| !result.success) {
            None => Ok(()),
            Some(failed) => bail!(
                "Sway refused `{command}`: {}",
                failed.error.unwrap_or_default()
            ),
        }
    }
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads the state, then tells whoever is watching what changed.
    async fn refresh(&self) -> anyhow::Result<()> {
        let _refreshing = self.refreshing.lock().await;
        let mut stream = connect(&self.connect).await?;
        let tree: Node = request(&mut stream, GET_TREE, "").await?;
        let workspaces = request(&mut stream, GET_WORKSPACES, "").await?;
        let outputs = request(&mut stream, GET_OUTPUTS, "").await?;
        self.update(&tree, workspaces, outputs);
        Ok(())
    }

    fn update(&self, tree: &Node, workspaces: Vec<WorkspaceInfo>, outputs: Vec<OutputEntry>) {
        let mut state = self.state();
        let apps = state.apps();
        let focused = state.focused_window();
        let places = state.workspace_places();
        let active = state.active_workspaces();
        let old_outputs = std::mem::replace(&mut state.outputs, outputs);
        state.set_tree(tree, workspaces);

        let windows_changed = state.apps() != apps;
        let focused_now = state.focused_window();
        let workspaces_changed = state.workspace_places() != places || state.outputs != old_outputs;
        let active_changed = state.active_workspaces() != active;
        let layouts: HashMap<_, _> = state
            .workspaces
            .iter()
            .map(|w| (workspace_id(w.info.id), w.layout.clone()))
            .collect();
        drop(state);

        if windows_changed {
            self.windows_changed.send_replace(());
        }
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
        if focused_now != focused {
            self.send(CompositorEvent::FocusedWindowChanged(
                focused_now.map(window_id),
            ));
        }
    }

    fn send(&self, event: CompositorEvent) {
        // This only fails if nobody is listening.
        let _ = self.events.send(event);
    }
}

impl State {
    fn set_tree(&mut self, tree: &Node, workspaces: Vec<WorkspaceInfo>) {
        let mut nodes = HashMap::new();
        self.windows.clear();
        for node in tree.nodes.iter().flat_map(|output| &output.nodes) {
            if node.kind != "workspace" {
                continue;
            }
            let hidden = node.name.as_deref() == Some(SCRATCHPAD);
            add_windows(node, (!hidden).then_some(node.id), &mut self.windows);
            nodes.insert(node.id, node);
        }

        self.workspaces = workspaces
            .into_iter()
            .map(|info| {
                let node = nodes.get(&info.id).map(|node| layout_node(node));
                WorkspaceEntry {
                    info,
                    // The command and the tree have different names for it.
                    layout: match node.map(|node| node.layout.as_str()) {
                        Some("stacked") => "stacking".to_owned(),
                        layout => layout.unwrap_or_default().to_owned(),
                    },
                    tiled: node.and_then(|node| node.nodes.first()).map(|n| n.id),
                }
            })
            .collect();

        let mut order = Vec::new();
        add_focus_order(tree, &mut order);
        let windows = &self.windows;
        let focused = windows.iter().find(|w| w.focused).map(|w| w.id);
        let mut history = Vec::with_capacity(windows.len());
        for id in focused
            .into_iter()
            .chain(self.focus_history.iter().copied())
            .chain(order)
        {
            if !history.contains(&id) && windows.iter().any(|w| w.id == id) {
                history.push(id);
            }
        }
        self.focus_history = history;
    }

    fn windows(&self) -> Vec<Window> {
        self.windows
            .iter()
            .map(|window| {
                let workspace = window
                    .workspace
                    .and_then(|id| self.workspaces.iter().find(|w| w.info.id == id));
                let focus_rank = self
                    .focus_history
                    .iter()
                    .position(|id| *id == window.id)
                    .unwrap_or(self.focus_history.len());
                Window {
                    id: window_id(window.id),
                    app_id: window.app_id.clone(),
                    title: window.title.clone(),
                    pid: window.pid,
                    workspaces: window.workspace.map(workspace_id).into_iter().collect(),
                    output: workspace.map(|w| w.info.output.clone()),
                    geometry: Some(window.geometry),
                    // Windows on other workspaces aren't visible, but aren't
                    // hidden either.
                    hidden: window.workspace.is_none()
                        || (!window.visible && workspace.is_some_and(|w| w.info.visible)),
                    focus_rank: focus_rank as i32,
                }
            })
            .collect()
    }

    fn outputs(&self) -> Vec<Output> {
        self.outputs
            .iter()
            .filter(|output| output.active)
            .map(|output| {
                let active: Vec<_> = self
                    .workspaces
                    .iter()
                    .map(|w| &w.info)
                    .filter(|w| w.visible && w.output == output.name)
                    .collect();
                let scale = output.scale.filter(|scale| *scale > 0.0).unwrap_or(1.0);
                let (width, height) = match &output.current_mode {
                    Some(mode) if mode.width > 0 && mode.height > 0 => (mode.width, mode.height),
                    _ => (
                        (f64::from(output.rect.width) * scale).round() as i32,
                        (f64::from(output.rect.height) * scale).round() as i32,
                    ),
                };
                Output {
                    name: output.name.clone(),
                    x: output.rect.x,
                    y: output.rect.y,
                    width,
                    height,
                    scale,
                    focused: active.iter().any(|w| w.focused),
                    active_workspaces: active.iter().map(|w| workspace_id(w.id)).collect(),
                }
            })
            .collect()
    }

    fn workspace(&self, id: &WorkspaceId) -> anyhow::Result<&WorkspaceEntry> {
        self.workspaces
            .iter()
            .find(|w| workspace_id(w.info.id) == *id)
            .with_context(|| format!("workspace {id} is gone"))
    }

    /// The workspace's name, as an argument of a command. Commands don't take
    /// the ids of workspaces.
    fn quoted_name(&self, id: &WorkspaceId) -> anyhow::Result<String> {
        let name = &self.workspace(id)?.info.name;
        // Sway keeps the backslash of an escaped quote, so escaping can't be used.
        let quote = ['"', '\''].into_iter().find(|quote| !name.contains(*quote));
        let quote = quote.with_context(|| format!("can't refer to a workspace named {name}"))?;
        Ok(format!("{quote}{name}{quote}"))
    }

    fn focused_window(&self) -> Option<i64> {
        self.windows.iter().find(|w| w.focused).map(|w| w.id)
    }

    /// The open windows and what app each belongs to.
    fn apps(&self) -> Vec<(i64, String)> {
        let windows = self.windows.iter();
        let mut apps: Vec<_> = windows.map(|w| (w.id, w.app_id.clone())).collect();
        apps.sort();
        apps
    }

    /// The workspaces, with their names and where each is.
    fn workspace_places(&self) -> Vec<(i64, String, String)> {
        self.workspaces
            .iter()
            .map(|w| (w.info.id, w.info.name.clone(), w.info.output.clone()))
            .collect()
    }

    /// The workspaces being shown, and whether each has focus.
    fn active_workspaces(&self) -> Vec<(i64, bool)> {
        let active = self.workspaces.iter().filter(|w| w.info.visible);
        active.map(|w| (w.info.id, w.info.focused)).collect()
    }
}

/// Adds the windows in a node, the ones on top first.
fn add_windows(node: &Node, workspace: Option<i64>, windows: &mut Vec<WindowEntry>) {
    if node.pid.is_some() {
        windows.push(to_window(node, workspace));
    }
    for child in node.floating_nodes.iter().rev().chain(&node.nodes) {
        add_windows(child, workspace, windows);
    }
}

/// Adds the ids in a node, following the most recently focused child first.
fn add_focus_order(node: &Node, order: &mut Vec<i64>) {
    order.push(node.id);
    let mut children: Vec<_> = node.nodes.iter().chain(&node.floating_nodes).collect();
    children.sort_by_key(|child| {
        let position = node.focus.iter().position(|id| *id == child.id);
        position.unwrap_or(usize::MAX)
    });
    for child in children {
        add_focus_order(child, order);
    }
}

/// The node that decides how a workspace is tiled. Changing the layout of a
/// workspace that has windows puts them all in a new container, and gives that
/// the layout instead.
fn layout_node(workspace: &Node) -> &Node {
    let mut node = workspace;
    while let [only] = node.nodes.as_slice()
        && !only.nodes.is_empty()
    {
        node = only;
    }
    node
}

fn to_window(node: &Node, workspace: Option<i64>) -> WindowEntry {
    let (outer, inner) = (node.rect, node.window_rect);
    let geometry = if inner.width > 0 && inner.height > 0 {
        Rect {
            x: outer.x + inner.x,
            y: outer.y + inner.y,
            width: inner.width,
            height: inner.height,
        }
    } else {
        Rect {
            x: outer.x,
            y: outer.y,
            width: outer.width,
            height: outer.height,
        }
    };
    let class = || node.window_properties.as_ref()?.class.clone();
    WindowEntry {
        id: node.id,
        app_id: node.app_id.clone().or_else(class).unwrap_or_default(),
        title: node.name.clone().unwrap_or_default(),
        pid: node.pid.filter(|pid| *pid > 0),
        workspace,
        geometry,
        visible: node.visible,
        focused: node.focused,
    }
}

fn to_workspace(workspace: &WorkspaceEntry) -> Workspace {
    let info = &workspace.info;
    Workspace {
        id: workspace_id(info.id),
        name: info.name.clone(),
        label: info.name.clone(),
        position: (info.num >= 0).then_some(info.num),
        output: Some(info.output.clone()),
        // The scratchpad isn't listed as a workspace.
        special: false,
        layout: Some(workspace.layout.clone()),
    }
}

/// Whether a process with this `/proc/<pid>/cgroup` was started by the systemd
/// user manager, such as by uwsm. Otherwise it's part of the login session.
fn in_user_manager(cgroup: &str) -> bool {
    cgroup.contains("/user@")
}

fn window_id(id: i64) -> WindowId {
    WindowId(id.to_string())
}

fn workspace_id(id: i64) -> WorkspaceId {
    WorkspaceId(id.to_string())
}

/// Without the option, switching to the current workspace can go to the
/// previous one instead, depending on the user's config.
fn switch_to(quoted_name: &str) -> String {
    format!("workspace --no-auto-back-and-forth {quoted_name}")
}

async fn follow_events(shared: Arc<Shared>, mut stream: Box<dyn Connection>) {
    loop {
        // Events that arrive while the state is being read only cause it to be
        // read once more.
        let changed = Notify::new();
        let closed = {
            let mut events = Box::pin(read_events(&mut stream, &changed));
            loop {
                tokio::select! {
                    closed = &mut events => break closed,
                    () = changed.notified() => {
                        if let Err(e) = shared.refresh().await {
                            warn!(error = %e, "Failed to read Sway's state");
                        }
                    }
                }
            }
        };

        // Sway disconnects clients that fall behind.
        warn!(error = %closed, "Sway's event stream closed, reconnecting");
        tokio::time::sleep(RECONNECT_DELAY).await;
        let reconnected = async {
            let stream = subscribe(&shared.connect).await?;
            shared.refresh().await?;
            anyhow::Ok(stream)
        };
        stream = match reconnected.await {
            Ok(stream) => stream,
            Err(e) => {
                warn!(error = %e, "Failed to reconnect to Sway");
                return;
            }
        };
    }
}

/// Reads events until there's an error, which is returned.
async fn read_events(stream: &mut Box<dyn Connection>, changed: &Notify) -> anyhow::Error {
    loop {
        match read_message(stream).await {
            Ok(_) => changed.notify_one(),
            Err(e) => return e,
        }
    }
}

async fn subscribe(connector: &Connect) -> anyhow::Result<Box<dyn Connection>> {
    #[derive(Deserialize)]
    struct Subscribed {
        success: bool,
    }

    let mut stream = connect(connector).await?;
    // `binding` is for changes made by a key binding that have no event.
    let events = r#"["workspace", "output", "window", "binding"]"#;
    let reply: Subscribed = request(&mut stream, SUBSCRIBE, events).await?;
    ensure!(reply.success, "Sway refused to send events");
    Ok(stream)
}

async fn connect(connect: &Connect) -> anyhow::Result<Box<dyn Connection>> {
    connect().await.context("Failed to connect to Sway")
}

async fn request<T: DeserializeOwned>(
    stream: &mut Box<dyn Connection>,
    kind: u32,
    payload: &str,
) -> anyhow::Result<T> {
    write_message(stream, kind, payload).await?;
    let (reply_kind, reply) = read_message(stream).await?;
    ensure!(reply_kind == kind, "Sway sent a reply of another type");
    // Titles come from the windows, and aren't always valid UTF-8.
    serde_json::from_str(&String::from_utf8_lossy(&reply))
        .context("Sway sent a reply that can't be read")
}

/// A message is a fixed string, its length, its type, then its contents. The
/// numbers are in the byte order of the machine.
async fn write_message(
    stream: &mut (impl AsyncWriteExt + Unpin),
    kind: u32,
    payload: &str,
) -> anyhow::Result<()> {
    let mut message = MAGIC.to_vec();
    message.extend(u32::try_from(payload.len())?.to_ne_bytes());
    message.extend(kind.to_ne_bytes());
    message.extend(payload.as_bytes());
    stream.write_all(&message).await?;
    Ok(())
}

async fn read_message(stream: &mut (impl AsyncReadExt + Unpin)) -> anyhow::Result<(u32, Vec<u8>)> {
    let mut magic = [0; MAGIC.len()];
    stream.read_exact(&mut magic).await?;
    ensure!(magic == *MAGIC, "Sway sent something that isn't a message");
    let mut number = [0; 4];
    stream.read_exact(&mut number).await?;
    let length = u32::from_ne_bytes(number);
    stream.read_exact(&mut number).await?;
    let kind = u32::from_ne_bytes(number);
    let mut payload = vec![0; length as usize];
    stream.read_exact(&mut payload).await?;
    Ok((kind, payload))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use tokio::io::DuplexStream;
    use tokio::sync::mpsc;

    const WINDOW_EVENT: u32 = (1 << 31) | 3;

    /// What the stand-in replies with.
    #[derive(Clone)]
    struct Replies {
        tree: Value,
        workspaces: Value,
        outputs: Value,
    }

    /// A stand-in for Sway that records the commands it receives.
    struct FakeSway {
        backend: SwayBackend,
        replies: Arc<Mutex<Replies>>,
        /// `true` sends an event, `false` closes the event stream.
        events: mpsc::UnboundedSender<bool>,
        commands: mpsc::UnboundedReceiver<String>,
    }

    impl FakeSway {
        async fn start() -> Self {
            Self::start_with(false).await
        }

        async fn start_with(run_by_systemd: bool) -> Self {
            let replies = Arc::new(Mutex::new(Replies {
                tree: tree(
                    json!([window(10, "firefox", true), window(11, "foot", false)]),
                    json!([]),
                ),
                workspaces: workspaces(1),
                outputs: outputs(1.5),
            }));
            let (events, events_rx) = mpsc::unbounded_channel();
            let (commands_tx, commands) = mpsc::unbounded_channel();
            let (connections, mut connections_rx) = mpsc::unbounded_channel();
            let events_rx = Arc::new(tokio::sync::Mutex::new(events_rx));
            let served = replies.clone();
            tokio::spawn(async move {
                while let Some(connection) = connections_rx.recv().await {
                    tokio::spawn(serve(
                        connection,
                        served.clone(),
                        events_rx.clone(),
                        commands_tx.clone(),
                    ));
                }
            });
            let connect: Connect = Box::new(move || {
                let (ours, theirs) = tokio::io::duplex(64);
                connections.send(theirs).unwrap();
                Box::pin(ready(Ok(Box::new(ours) as Box<dyn Connection>)))
            });
            Self {
                backend: SwayBackend::with_connection(connect, run_by_systemd)
                    .await
                    .unwrap(),
                replies,
                events,
                commands,
            }
        }

        /// Changes the replies without an event.
        fn set(&self, change: impl FnOnce(&mut Replies)) {
            change(&mut self.replies.lock().unwrap());
        }

        fn change(&self, change: impl FnOnce(&mut Replies)) {
            self.set(change);
            self.events.send(true).unwrap();
        }
    }

    async fn serve(
        mut connection: DuplexStream,
        replies: Arc<Mutex<Replies>>,
        events: Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<bool>>>,
        commands: mpsc::UnboundedSender<String>,
    ) {
        while let Ok((kind, payload)) = read_message(&mut connection).await {
            let current = replies.lock().unwrap().clone();
            let reply = match kind {
                RUN_COMMAND => {
                    let command = String::from_utf8(payload).unwrap();
                    let reply = if command.contains("con_id=999") {
                        json!([{"success": false, "error": "No matching node."}])
                    } else {
                        json!([{"success": true}])
                    };
                    commands.send(command).unwrap();
                    reply
                }
                GET_TREE => current.tree,
                GET_WORKSPACES => current.workspaces,
                GET_OUTPUTS => current.outputs,
                SUBSCRIBE => json!({"success": true}),
                kind => panic!("unexpected message type {kind}"),
            };
            write_message(&mut connection, kind, &reply.to_string())
                .await
                .unwrap();
            if kind == SUBSCRIBE {
                let mut events = events.lock().await;
                while let Some(true) = events.recv().await {
                    write_message(&mut connection, WINDOW_EVENT, r#"{"change": "focus"}"#)
                        .await
                        .unwrap();
                }
                return;
            }
        }
    }

    fn rect(x: i32, y: i32, width: i32, height: i32) -> Value {
        json!({"x": x, "y": y, "width": width, "height": height})
    }

    fn node(id: i64, kind: &str, name: &str, layout: &str, nodes: Value) -> Value {
        let ids: Vec<_> = nodes.as_array().unwrap().iter().map(|n| &n["id"]).collect();
        json!({
            "id": id, "type": kind, "name": name, "layout": layout, "focused": false,
            "focus": ids, "rect": rect(0, 0, 1280, 720), "window_rect": rect(0, 0, 0, 0),
            "nodes": nodes, "floating_nodes": [],
        })
    }

    fn window(id: i64, app_id: &str, focused: bool) -> Value {
        let mut window = node(id, "con", &format!("{app_id} window"), "none", json!([]));
        window["app_id"] = app_id.into();
        window["pid"] = 42.into();
        window["visible"] = true.into();
        window["focused"] = focused.into();
        window["rect"] = rect(10, 20, 304, 402);
        window["window_rect"] = rect(2, 0, 300, 400);
        window
    }

    /// Workspaces 1 and 2 on DP-1, and 3 on DP-2.
    fn tree(on_first: Value, in_scratchpad: Value) -> Value {
        let mut scratchpad = node(-2, "workspace", SCRATCHPAD, "splith", json!([]));
        scratchpad["floating_nodes"] = in_scratchpad;
        let mut mpv = window(30, "mpv", false);
        // An X11 window.
        mpv["app_id"] = Value::Null;
        mpv["window_properties"] = json!({"class": "Mpv", "instance": "mpv"});
        node(
            0,
            "root",
            "root",
            "splith",
            json!([
                node(-1, "output", "__i3", "output", json!([scratchpad])),
                node(
                    100,
                    "output",
                    "DP-1",
                    "output",
                    json!([
                        node(1, "workspace", "1", "splith", on_first),
                        node(2, "workspace", "2: \"web\"", "splith", json!([])),
                    ])
                ),
                node(
                    101,
                    "output",
                    "DP-2",
                    "output",
                    json!([node(3, "workspace", "chat", "tabbed", json!([mpv]))])
                ),
            ]),
        )
    }

    fn workspaces(focused: i64) -> Value {
        let workspace = |id: i64, name: &str, num: i64, output: &str| {
            json!({
                "id": id, "name": name, "num": num, "output": output,
                "visible": id == focused || id == 3, "focused": id == focused,
                "layout": "splith", "urgent": false,
            })
        };
        json!([
            workspace(1, "1", 1, "DP-1"),
            workspace(2, "2: \"web\"", 2, "DP-1"),
            workspace(3, "chat", -1, "DP-2"),
        ])
    }

    fn outputs(scale: f64) -> Value {
        json!([
            {
                "name": "DP-1", "active": true, "scale": scale, "rect": rect(0, 0, 1280, 720),
                "current_mode": {"width": 1920, "height": 1080, "refresh": 60000},
            },
            {
                "name": "DP-2", "active": true, "scale": 2.0, "rect": rect(1280, 0, 1280, 720),
                "current_mode": {"width": 0, "height": 0, "refresh": 0},
            },
            {"name": "DP-3", "active": false, "rect": rect(0, 0, 0, 0), "current_workspace": null},
            {"name": "HMD", "non_desktop": true},
        ])
    }

    fn id(id: i64) -> WorkspaceId {
        workspace_id(id)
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
        let sway = FakeSway::start().await;
        let backend = &sway.backend;

        let workspaces = backend.workspaces();
        assert_eq!(workspaces.len(), 3);
        assert_eq!(workspaces[1].position, Some(2));
        assert_eq!(workspaces[2].position, None);
        assert_eq!(workspaces[2].label, "chat");
        assert_eq!(workspaces[2].output.as_deref(), Some("DP-2"));
        assert_eq!(workspaces[2].layout.as_deref(), Some("tabbed"));
        assert_eq!(backend.focused_workspace().await.unwrap().id, id(1));

        let windows = backend.windows();
        assert_eq!(windows.len(), 3);
        assert_eq!(windows[0].app_id, "firefox");
        assert_eq!(windows[0].workspaces, [id(1)]);
        assert_eq!(windows[0].output.as_deref(), Some("DP-1"));
        assert_eq!(
            windows[0].geometry,
            Some(Rect {
                x: 12,
                y: 20,
                width: 300,
                height: 400
            })
        );
        assert_eq!(windows[2].app_id, "Mpv");
        assert_eq!(backend.focused_window().await, Some(window_id(10)));

        // The others are turned off, or not part of the desktop.
        let outputs = backend.outputs();
        assert_eq!(outputs.len(), 2);
        assert_eq!((outputs[0].width, outputs[0].scale), (1920, 1.5));
        assert_eq!((outputs[1].width, outputs[1].x), (2560, 1280));
        assert!(outputs[0].focused && !outputs[1].focused);
        assert_eq!(outputs[1].active_workspaces, [id(3)]);
    }

    #[tokio::test]
    async fn changes_are_reported_after_the_state_is_updated() {
        let sway = FakeSway::start().await;
        let backend = &sway.backend;
        let mut events = backend.events();
        let mut opened = backend.watch_windows();
        next(&mut opened).await;

        sway.change(|replies| replies.workspaces = workspaces(2));
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::ActiveWorkspaceChanged
        );
        assert_eq!(backend.focused_workspace().await.unwrap().id, id(2));

        sway.change(|replies| {
            replies.tree = tree(json!([window(12, "gimp", true)]), json!([]));
        });
        next(&mut opened).await;
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::FocusedWindowChanged(Some(window_id(12)))
        );

        sway.change(|replies| replies.outputs = outputs(1.0));
        assert_eq!(next(&mut events).await, CompositorEvent::WorkspacesChanged);
    }

    #[tokio::test]
    async fn windows_are_ranked_by_when_they_had_focus() {
        let sway = FakeSway::start().await;
        let mut events = sway.backend.events();
        let order = || {
            let mut windows = sway.backend.windows();
            windows.sort_by_key(|w| w.focus_rank);
            windows.into_iter().map(|w| w.id.0).collect::<Vec<_>>()
        };
        let focus = |id: i64| {
            sway.change(|replies| {
                replies.tree = tree(
                    json!([
                        window(10, "firefox", id == 10),
                        window(11, "foot", id == 11)
                    ]),
                    json!([]),
                );
            });
        };
        // Until one is focused, it's the order Sway has.
        assert_eq!(order(), ["10", "11", "30"]);

        focus(11);
        next(&mut events).await;
        assert_eq!(order(), ["11", "10", "30"]);

        // Focus going to a panel doesn't change which window was last.
        focus(0);
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::FocusedWindowChanged(None)
        );
        assert_eq!(order(), ["11", "10", "30"]);
    }

    #[tokio::test]
    async fn only_covered_and_scratchpad_windows_are_hidden() {
        let sway = FakeSway::start().await;
        let windows = |focused_workspace| {
            sway.set(|replies| {
                let mut covered = window(11, "covered", false);
                covered["visible"] = false.into();
                let mut scratchpad = window(12, "scratchpad", false);
                scratchpad["visible"] = false.into();
                replies.tree = tree(
                    json!([window(10, "shown", true), covered]),
                    json!([scratchpad]),
                );
                replies.workspaces = workspaces(focused_workspace);
            });
            async {
                sway.backend.refresh().await.unwrap();
                let windows = sway.backend.windows().into_iter();
                let mut hidden: Vec<_> = windows
                    .filter(|w| w.hidden)
                    .map(|w| (w.app_id, w.workspaces))
                    .collect();
                hidden.sort();
                hidden
            }
        };

        let scratchpad = ("scratchpad".to_owned(), vec![]);
        assert_eq!(
            windows(1).await,
            [("covered".to_owned(), vec![id(1)]), scratchpad.clone()]
        );
        // On a workspace that isn't being shown.
        assert_eq!(windows(2).await, [scratchpad]);
    }

    #[tokio::test]
    async fn floating_windows_come_before_what_they_cover() {
        let sway = FakeSway::start().await;
        sway.set(|replies| {
            let first = &mut replies.tree["nodes"][1]["nodes"][0];
            first["floating_nodes"] = json!([window(20, "below", false), window(21, "top", false)]);
        });
        sway.backend.refresh().await.unwrap();
        let ids: Vec<_> = sway.backend.windows().into_iter().map(|w| w.id.0).collect();
        assert_eq!(ids, ["21", "20", "10", "11", "30"]);
    }

    #[tokio::test]
    async fn layouts_are_of_the_container_that_has_every_window() {
        let mut sway = FakeSway::start().await;
        assert!(sway.backend.watch_layout(&id(99)).is_none());
        let mut layout = sway.backend.watch_layout(&id(1)).unwrap();
        next(&mut layout).await;

        sway.change(|replies| {
            let all = json!([window(10, "firefox", true), window(11, "foot", false)]);
            let wrapper = node(50, "con", "", "stacked", all);
            replies.tree = tree(json!([wrapper]), json!([]));
        });
        next(&mut layout).await;
        assert_eq!(
            sway.backend.workspaces()[0].layout.as_deref(),
            Some("stacking")
        );

        sway.backend.set_layout(&id(1), "tabbed").await.unwrap();
        // This one has no windows, so it has to be focused.
        sway.backend.set_layout(&id(2), "splitv").await.unwrap();
        for expected in [
            "[con_id=10] layout tabbed",
            "workspace --no-auto-back-and-forth '2: \"web\"'; layout splitv",
        ] {
            assert_eq!(sway.commands.recv().await.unwrap(), expected);
        }
    }

    #[tokio::test]
    async fn reconnects_when_disconnected() {
        let sway = FakeSway::start().await;
        let mut events = sway.backend.events();
        sway.set(|replies| replies.workspaces = workspaces(2));
        sway.events.send(false).unwrap();
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::ActiveWorkspaceChanged
        );
        sway.change(|replies| replies.workspaces = workspaces(1));
        assert_eq!(
            next(&mut events).await,
            CompositorEvent::ActiveWorkspaceChanged
        );
    }

    #[tokio::test]
    async fn exits_unless_systemd_stops_it() {
        let mut sway = FakeSway::start().await;
        assert!(sway.backend.exit().await.unwrap());
        assert_eq!(sway.commands.recv().await.unwrap(), "exit");

        let mut sway = FakeSway::start_with(true).await;
        assert!(!sway.backend.exit().await.unwrap());
        assert!(sway.commands.try_recv().is_err());
    }

    #[test]
    fn knows_whether_systemd_runs_it() {
        let user = "0::/user.slice/user-1000.slice";
        assert!(!in_user_manager(&format!("{user}/session-3.scope\n")));
        assert!(in_user_manager(&format!(
            "{user}/user@1000.service/session.slice/wayland-wm@sway.service\n"
        )));
    }

    #[tokio::test]
    async fn commands_refer_to_windows_by_id_and_workspaces_by_name() {
        let mut sway = FakeSway::start().await;
        let backend = &sway.backend;
        backend.focus_window(&window_id(10)).await.unwrap();
        backend.close_window(&window_id(11)).await.unwrap();
        backend.focus_workspace(&id(2)).await.unwrap();
        backend.move_focused_window_to(&id(3)).await.unwrap();
        backend.focus_previous_workspace().await.unwrap();
        backend.focus_next_workspace().await.unwrap();

        for expected in [
            "[con_id=10] focus",
            "[con_id=11] kill",
            "workspace --no-auto-back-and-forth '2: \"web\"'",
            "move --no-auto-back-and-forth container to workspace \"chat\"; \
             workspace --no-auto-back-and-forth \"chat\"",
            "workspace prev_on_output",
            "workspace next_on_output",
        ] {
            assert_eq!(sway.commands.recv().await.unwrap(), expected);
        }

        assert!(backend.focus_window(&window_id(999)).await.is_err());
        assert!(backend.focus_workspace(&id(99)).await.is_err());
    }
}
