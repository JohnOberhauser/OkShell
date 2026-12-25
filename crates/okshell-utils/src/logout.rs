use okshell_services::compositor_service;
use std::process::Stdio;
use tokio::process::Command;

pub fn logout() {
    tokio::spawn(async {
        // Stopping the user manager while the compositor keeps running would
        // leave a session without the services the shell needs.
        match compositor_service().exit().await {
            Ok(true) => return,
            Ok(false) => {}
            Err(e) => {
                tracing::error!(error = %e, "failed to exit the compositor");
                return;
            }
        }

        let result = Command::new("systemctl")
            .args(["--user", "exit"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .await;

        match result {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr);
                tracing::error!(
                    status = %out.status,
                    stderr = %stderr.trim(),
                    "logout systemctl --user exit failed"
                );
            }
            Err(e) => {
                tracing::error!(error = %e, "failed to execute systemctl logout");
            }
        }
    });
}
