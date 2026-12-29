//! Finds the apps that receive a screen share. Compositors only say what is
//! captured, but PipeWire links each shared video stream to whoever reads it.

use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{self, BufReader, Read};
use std::process::{Child, Command, Stdio};
use tokio::sync::watch;
use tracing::warn;

/// Follows the PipeWire graph until dropped.
pub(super) struct Viewers {
    names: watch::Receiver<Vec<String>>,
    pw_dump: Child,
}

impl Viewers {
    pub(super) fn start() -> io::Result<Self> {
        let mut pw_dump = Command::new("pw-dump")
            .args(["--monitor", "--no-colors"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdout = pw_dump.stdout.take().expect("stdout is piped");

        let (tx, names) = watch::channel(Vec::new());
        // Ends when `pw-dump` is killed, since that closes its output.
        std::thread::spawn(move || {
            if let Err(err) = follow(BufReader::new(stdout), &tx) {
                warn!(error = %err, "Can't read the output of pw-dump");
            }
        });

        Ok(Self { names, pw_dump })
    }

    /// Sorted and without duplicates.
    pub(super) fn names(&self) -> Vec<String> {
        self.names.borrow().clone()
    }

    /// Waits until the names change. Returns false once they no longer can.
    pub(super) async fn changed(&mut self) -> bool {
        self.names.changed().await.is_ok()
    }
}

impl Drop for Viewers {
    fn drop(&mut self) {
        let _ = self.pw_dump.kill();
        let _ = self.pw_dump.wait();
    }
}

/// `pw-dump` writes an array with every object, then one with the changed
/// objects each time something changes.
fn follow(output: impl Read, names: &watch::Sender<Vec<String>>) -> serde_json::Result<()> {
    let mut graph = Graph::default();
    for objects in serde_json::Deserializer::from_reader(output).into_iter::<Vec<Object>>() {
        graph.update(objects?);
        let viewers = graph.viewers();
        names.send_if_modified(|names| {
            let changed = *names != viewers;
            *names = viewers;
            changed
        });
    }
    Ok(())
}

#[derive(Deserialize)]
struct Object {
    id: u32,
    /// Null when the object was removed.
    info: Option<Info>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Info {
    props: Option<HashMap<String, Value>>,
    state: Option<String>,
    /// Only links have these.
    output_node_id: Option<u32>,
    input_node_id: Option<u32>,
}

impl Info {
    fn prop(&self, key: &str) -> Option<&str> {
        self.props.as_ref()?.get(key)?.as_str()
    }

    fn is_video(&self) -> bool {
        self.prop("media.class")
            .is_some_and(|class| class.contains("Video"))
    }

    fn is_camera(&self) -> bool {
        self.prop("media.role") == Some("Camera") || self.prop("device.api").is_some()
    }

    fn app_name(&self) -> Option<&str> {
        self.prop("application.name")
            .or_else(|| self.prop("application.process.binary"))
            .filter(|name| !name.is_empty())
    }
}

#[derive(Default)]
struct Graph(HashMap<u32, Info>);

impl Graph {
    fn update(&mut self, objects: Vec<Object>) {
        for Object { id, info } in objects {
            match info {
                Some(info) => self.0.insert(id, info),
                None => self.0.remove(&id),
            };
        }
    }

    fn viewers(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .0
            .values()
            .filter_map(|link| self.viewer(link))
            .map(str::to_string)
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// The app on the receiving end of `link`, if it carries a screen share.
    fn viewer(&self, link: &Info) -> Option<&str> {
        let source = self.0.get(&link.output_node_id?)?;
        let viewer = self.0.get(&link.input_node_id?)?;
        // An app can stay linked to a share it has paused.
        if link.state.as_deref() == Some("paused")
            || source.is_camera()
            || !(source.is_video() || viewer.is_video())
        {
            return None;
        }

        viewer
            .app_name()
            .or_else(|| self.client(viewer)?.app_name())
            .or_else(|| viewer.prop("node.name"))
    }

    /// The connection to PipeWire that `node` belongs to.
    fn client(&self, node: &Info) -> Option<&Info> {
        let id = node.props.as_ref()?.get("client.id")?.as_u64()?;
        self.0.get(&u32::try_from(id).ok()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn node(id: u32, props: Value) -> Value {
        json!({
            "id": id, "type": "PipeWire:Interface:Node", "version": 3,
            "info": { "state": "running", "error": null, "props": props, "params": {} },
        })
    }

    fn link(id: u32, from: u32, to: u32, state: &str) -> Value {
        json!({
            "id": id, "type": "PipeWire:Interface:Link", "version": 3,
            "info": {
                "output-node-id": from, "output-port-id": 90,
                "input-node-id": to, "input-port-id": 91,
                "state": state, "error": null, "props": { "client.id": 30 },
            },
        })
    }

    fn screen(id: u32) -> Value {
        node(
            id,
            json!({"media.class": "Video/Source", "node.name": "xdph-streaming-1"}),
        )
    }

    fn app(id: u32, name: &str) -> Value {
        node(
            id,
            json!({"media.class": "Stream/Input/Video", "application.name": name}),
        )
    }

    /// The viewers after `pw-dump` wrote each of `updates`.
    fn viewers(updates: &[Value]) -> Vec<String> {
        let output: String = updates.iter().map(|u| format!("{u:#}\n")).collect();
        let (tx, rx) = watch::channel(Vec::new());
        follow(output.as_bytes(), &tx).unwrap();
        rx.borrow().clone()
    }

    #[test]
    fn follows_apps_joining_and_leaving() {
        let start = json!([
            {"id": 0, "type": "PipeWire:Interface:Core", "info": {"props": {}}},
            {"id": 5, "type": "PipeWire:Interface:Metadata", "props": {}, "metadata": []},
            screen(40), app(50, "OBS"), app(51, "Firefox"),
            link(60, 40, 50, "active"),
        ]);
        let joined = json!([link(61, 40, 51, "active")]);
        let left = json!([{"id": 60, "info": null}]);

        assert_eq!(viewers(std::slice::from_ref(&start)), ["OBS"]);
        assert_eq!(
            viewers(&[start.clone(), joined.clone()]),
            ["Firefox", "OBS"]
        );
        assert_eq!(viewers(&[start, joined, left]), ["Firefox"]);
    }

    #[test]
    fn cameras_audio_and_paused_shares_do_not_count() {
        let camera = node(
            41,
            json!({"media.class": "Video/Source", "media.role": "Camera", "device.api": "v4l2"}),
        );
        let music = node(42, json!({"media.class": "Stream/Output/Audio"}));
        let speakers = node(43, json!({"media.class": "Audio/Sink"}));
        let names = viewers(&[json!([
            screen(40),
            camera,
            music,
            speakers,
            app(50, "OBS"),
            link(60, 41, 50, "active"),
            link(61, 42, 43, "active"),
            link(62, 40, 50, "paused"),
        ])]);
        assert!(names.is_empty(), "{names:?}");
    }

    #[test]
    fn unnamed_streams_use_the_name_of_their_client() {
        let stream = node(
            50,
            json!({
                "media.class": "Stream/Input/Video",
                "node.name": "webrtc-consume-stream",
                "client.id": 30,
            }),
        );
        let client = json!({
            "id": 30, "type": "PipeWire:Interface:Client",
            "info": {"props": {"application.process.binary": "chromium"}},
        });
        let link = link(60, 40, 50, "active");

        assert_eq!(
            viewers(&[json!([screen(40), stream, client, link])]),
            ["chromium"]
        );
        assert_eq!(
            viewers(&[json!([screen(40), stream, link])]),
            ["webrtc-consume-stream"]
        );
    }
}
