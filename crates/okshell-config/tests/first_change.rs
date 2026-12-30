//! In its own file, and so its own process, because it changes `HOME`.

use okshell_config::config_manager::config_manager;
use okshell_config::schema::theme::Themes;
use reactive_graph::prelude::GetUntracked;

#[test]
fn settings_changed_without_an_active_profile_are_kept() {
    let home = std::env::temp_dir().join(format!("okshell-first-change-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    // SAFETY: this is the only test in the process and nothing else is running yet.
    unsafe { std::env::set_var("HOME", &home) };

    let manager = config_manager();
    assert_eq!(manager.active_profile().get_untracked(), None);

    manager.update_config(|config| config.theme.theme = Themes::NordDark);
    let profile = manager.active_profile().get_untracked();
    let theme = manager.config().get_untracked().theme.theme;

    // The second change must not undo the first one.
    manager.update_config(|config| config.wallpaper.cycle_enabled = true);
    let config = manager.config().get_untracked();
    std::fs::remove_dir_all(&home).ok();

    assert_eq!(profile.as_deref(), Some("default"));
    assert_eq!(theme, Themes::NordDark);
    assert_eq!(config.theme.theme, Themes::NordDark);
    assert!(config.wallpaper.cycle_enabled);
}
