use std::process::Stdio;
use tokio::process::Command;

/// Copies `text` to the clipboard.
pub async fn copy_text(text: &str) -> anyhow::Result<()> {
    // wl-copy reads from stdin; don't pass as an argument.
    let mut child = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;

    {
        use tokio::io::AsyncWriteExt;
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("wl-copy stdin unavailable"))?;
        stdin.write_all(text.as_bytes()).await?;
        // close stdin so wl-copy commits
        stdin.shutdown().await?;
    }

    let status = child.wait().await?;
    if !status.success() {
        anyhow::bail!("wl-copy failed with status {status}");
    }

    Ok(())
}
