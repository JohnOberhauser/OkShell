//! Talking to a compositor over its IPC socket.

use anyhow::Context;
use futures::future::BoxFuture;
use serde::Serialize;
use std::io;
use std::path::Path;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader, Lines};
use tokio::net::UnixStream;

pub(super) trait Connection: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Connection for T {}

/// Opens a connection to the compositor. Tests replace the socket with a stand-in.
pub(super) type Connect =
    Box<dyn Fn() -> BoxFuture<'static, io::Result<Box<dyn Connection>>> + Send + Sync>;

pub(super) type ReplyLines = Lines<BufReader<Box<dyn Connection>>>;

pub(super) fn connect_to(socket: &Path) -> Connect {
    let socket = socket.to_owned();
    Box::new(move || {
        let socket = socket.clone();
        Box::pin(async move {
            let stream = UnixStream::connect(socket).await?;
            Ok(Box::new(stream) as Box<dyn Connection>)
        })
    })
}

/// Sends a request over a new connection, and returns the lines sent back.
pub(super) async fn send_line(
    connect: &Connect,
    request: &impl Serialize,
) -> anyhow::Result<ReplyLines> {
    let mut stream = connect()
        .await
        .context("Failed to connect to the compositor")?;
    let mut message = serde_json::to_string(request)?;
    message.push('\n');
    stream.write_all(message.as_bytes()).await?;
    Ok(BufReader::new(stream).lines())
}

/// Whether the compositor that owns this socket was started by the systemd user
/// manager, such as by uwsm, and so stops along with it. Otherwise it's part of
/// the login session. `None` if that can't be found out.
pub(super) async fn run_by_systemd(socket: &Path) -> Option<bool> {
    let stream = UnixStream::connect(socket).await.ok()?;
    let pid = stream.peer_cred().ok()?.pid()?;
    let cgroup = tokio::fs::read_to_string(format!("/proc/{pid}/cgroup")).await;
    Some(in_user_manager(&cgroup.ok()?))
}

/// Takes the contents of `/proc/<pid>/cgroup`.
fn in_user_manager(cgroup: &str) -> bool {
    cgroup.contains("/user@")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_whether_systemd_runs_it() {
        let user = "0::/user.slice/user-1000.slice";
        assert!(!in_user_manager(&format!("{user}/session-3.scope\n")));
        assert!(in_user_manager(&format!(
            "{user}/user@1000.service/session.slice/wayland-wm@hyprland.desktop.service\n"
        )));
    }
}
