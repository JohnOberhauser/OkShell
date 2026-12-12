use okshell_services::hyprland_service;
use tracing::error;

/// Focuses a window with this Hyprland class, switching to its workspace.
/// Prefers a window on the active workspace. Returns `false` if none are open.
pub(crate) fn focus_class(class: &str) -> bool {
    let hyprland = hyprland_service();
    let mut matching: Vec<_> = hyprland
        .clients
        .get()
        .iter()
        .filter(|c| c.class.get() == class)
        .cloned()
        .collect();

    if matching.is_empty() {
        return false;
    }
    matching.sort_by_key(|c| c.address.get());

    tokio::spawn(async move {
        let active_ws = hyprland
            .active_workspace()
            .await
            .as_ref()
            .map(|ws| ws.address.get());

        let target = matching
            .iter()
            .find(|c| Some(c.workspace.get().address) == active_ws)
            .unwrap_or(&matching[0]);

        let command = format!(
            "hl.dsp.focus({{ window = \"address:0x{}\" }})",
            target.address.get()
        );
        if let Err(e) = hyprland.dispatch(&command).await {
            error!(error = %e, "Failed to focus client");
        }
    });

    true
}
