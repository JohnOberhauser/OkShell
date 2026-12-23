use okshell_services::compositor_service;
use tracing::error;

/// Focuses a window with this app id, switching to its workspace.
/// Prefers a window on the active workspace. Returns `false` if none are open.
pub(crate) fn focus_app(app_id: &str) -> bool {
    let compositor = compositor_service();
    let mut matching: Vec<_> = compositor
        .windows()
        .into_iter()
        .filter(|w| w.app_id == app_id)
        .collect();

    if matching.is_empty() {
        return false;
    }
    matching.sort_by(|a, b| a.id.cmp(&b.id));

    tokio::spawn(async move {
        let focused = compositor.focused_workspace().await.map(|ws| ws.id);

        let target = matching
            .iter()
            .find(|w| focused.as_ref().is_some_and(|id| w.workspaces.contains(id)))
            .unwrap_or(&matching[0]);

        if let Err(e) = compositor.focus_window(&target.id).await {
            error!(error = %e, "Failed to focus window");
        }
    });

    true
}
