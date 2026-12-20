//! Apps provided by OkShell itself (e.g. the settings window) rather than by an
//! installed .desktop file. Exposed as in-memory `DesktopAppInfo`s so the launcher
//! and dock can treat them like any other app.

use crate::app_info::find_app_info;
use crate::launch::launch_detached;
use gio_unix::DesktopAppInfo;
use relm4::gtk::glib::{self, GString};
use relm4::gtk::prelude::AppInfoExt;

const SHELL_APP_KEY: &str = "X-OkShell-ShellApp";
const SETTINGS_ID: &str = "okshell-settings.desktop";

/// Hyprland class of OkShell's settings window.
pub const SETTINGS_CLASS: &str = "okshell";

/// An in-memory desktop entry for OkShell's settings window.
pub fn settings_app_info() -> Option<DesktopAppInfo> {
    // Exec is required for GIO to accept the entry, but it is never run:
    // `launch()` intercepts this entry and calls `okshell_settings::open_settings()` instead.
    let data = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=OkShell Settings\n\
         Comment=Configure OkShell\n\
         Exec=okshell\n\
         Icon=preferences-system\n\
         {SHELL_APP_KEY}=settings\n"
    );
    let kf = glib::KeyFile::new();
    kf.load_from_data(&data, glib::KeyFileFlags::NONE).ok()?;
    DesktopAppInfo::from_keyfile(&kf)
}

pub fn is_settings(info: &DesktopAppInfo) -> bool {
    info.string(SHELL_APP_KEY).as_deref() == Some("settings")
}

/// Resolve a Hyprland class to app info, including OkShell's own settings window.
pub fn app_info_for_class(class: &str) -> Option<DesktopAppInfo> {
    if class == SETTINGS_CLASS {
        settings_app_info()
    } else {
        find_app_info(class)
    }
}

/// Stable id for launcher/dock entries. Keyfile-built entries return `None` from `id()`,
/// so use this everywhere instead of `info.id()`.
pub fn launcher_id(info: &DesktopAppInfo) -> Option<GString> {
    if is_settings(info) {
        Some(GString::from(SETTINGS_ID))
    } else {
        info.id()
    }
}

/// Best guess at the Hyprland window class an app will use, for pinning an app that
/// isn't running. Prefers `StartupWMClass`, then the desktop id without `.desktop`;
/// both resolve back to this entry through `find_app_info`.
pub fn guess_class(info: &DesktopAppInfo) -> Option<String> {
    if is_settings(info) {
        return Some(SETTINGS_CLASS.to_string());
    }
    if let Some(wm_class) = info.string("StartupWMClass")
        && !wm_class.trim().is_empty()
    {
        return Some(wm_class.trim().to_string());
    }
    let id = info.id()?;
    Some(id.strip_suffix(".desktop").unwrap_or(&id).to_string())
}

/// Hyprland class to hand to `set_icon` so the settings entry uses the settings icon path.
pub fn icon_class(info: &DesktopAppInfo) -> Option<String> {
    is_settings(info).then(|| SETTINGS_CLASS.to_string())
}

pub fn launch(info: &DesktopAppInfo) {
    if is_settings(info) {
        okshell_settings::open_settings();
    } else {
        launch_detached(info);
    }
}

/// Closes OkShell's own window directly rather than through Hyprland.
/// Returns `true` if `class` was handled.
pub fn close_shell_app(class: &str) -> bool {
    if class != SETTINGS_CLASS {
        return false;
    }
    okshell_settings::close_settings();
    true
}
