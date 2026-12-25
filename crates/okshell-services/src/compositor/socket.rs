//! Sending lines of JSON over a compositor's IPC socket.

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
