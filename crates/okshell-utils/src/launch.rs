use gio_unix::DesktopAppInfo;
use relm4::gtk::prelude::AppInfoExt;
use std::os::unix::prelude::CommandExt;
use std::process::{Command, Stdio};
use tracing::warn;

pub fn launch_detached(app: &DesktopAppInfo) {
    if let Some(id) = app.id() {
        let _ = Command::new("gtk4-launch")
            .arg(id.as_str())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .map(|mut child| child.wait());
    }
}

/// Runs a user's command line with `sh`, without waiting for it to finish.
pub fn run_shell_command(command: &str) {
    if command.trim().is_empty() {
        return;
    }

    let child = tokio::process::Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn();
    match child {
        Ok(mut child) => {
            let command = command.to_string();
            tokio::spawn(async move {
                match child.wait().await {
                    Ok(status) if !status.success() => warn!(%command, %status, "command failed"),
                    Ok(_) => {}
                    Err(err) => warn!(%command, error = %err, "cannot wait for command"),
                }
            });
        }
        Err(err) => warn!(%command, error = %err, "cannot run command"),
    }
}
