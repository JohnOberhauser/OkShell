use crate::clipboard::copy_text;
use okshell_i18n::t;
use okshell_screenshot::{ScreenshotError, pick_color};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;
use tracing::error;

async fn notify(color: &str) {
    if let Err(e) = Command::new("notify-send")
        .arg(t!("color-picker-copied", color = color))
        .arg("--app-name")
        .arg(t!("color-picker-app-name"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
    {
        error!("notify-send failed: {e}");
    }
}

/// Let the user pick a color from the screen, then copy it to the clipboard.
/// Must be called on the GTK thread.
pub fn spawn_color_picker(delay_millis: u64) {
    let runtime = tokio::runtime::Handle::current();
    pick_color(Duration::from_millis(delay_millis), move |result| {
        let color = match result {
            Ok(color) => color,
            Err(ScreenshotError::Cancelled) => return,
            Err(e) => {
                error!("color picker failed: {e}");
                return;
            }
        };

        runtime.spawn(async move {
            if let Err(e) = copy_text(&color).await {
                error!("wl-copy failed: {e}");
                return;
            }
            notify(&color).await;
        });
    });
}
