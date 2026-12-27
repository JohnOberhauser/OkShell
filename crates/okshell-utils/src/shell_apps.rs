//! Apps provided by OkShell itself (e.g. the settings window) rather than by an
//! installed .desktop file. Exposed as in-memory `DesktopAppInfo`s so the launcher
//! and dock can treat them like any other app.

use crate::app_info::find_app_info;
use crate::launch::launch_detached;
use gio_unix::DesktopAppInfo;
use relm4::gtk::prelude::AppInfoExt;
use relm4::gtk::{
    self,
    glib::{self, GString},
};

const SHELL_APP_KEY: &str = "X-OkShell-ShellApp";
const SETTINGS_ID: &str = "okshell-settings.desktop";
const INSPECTOR_ID: &str = "okshell-inspector.desktop";

/// Window class of OkShell's settings window.
pub const SETTINGS_CLASS: &str = "okshell";

/// Window class of the GTK inspector. See [`open_inspector`].
pub const INSPECTOR_CLASS: &str = "okshell-inspector";

/// An in-memory desktop entry for OkShell's settings window.
pub fn settings_app_info() -> Option<DesktopAppInfo> {
    shell_app_info(
        "settings",
        "OkShell Settings",
        "Configure OkShell",
        "preferences-system",
    )
}

/// An in-memory desktop entry for the GTK inspector. For the dock only: it's a
/// debugging tool, so the launcher doesn't list it.
fn inspector_app_info() -> Option<DesktopAppInfo> {
    shell_app_info(
        "inspector",
        "GTK Inspector",
        "Inspect OkShell's widgets and CSS",
        "applications-development",
    )
}

fn shell_app_info(key: &str, name: &str, comment: &str, icon: &str) -> Option<DesktopAppInfo> {
    // Exec is required for GIO to accept the entry, but it is never run:
    // `launch()` intercepts these entries and opens the window itself.
    let data = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={name}\n\
         Comment={comment}\n\
         Exec=okshell\n\
         Icon={icon}\n\
         {SHELL_APP_KEY}={key}\n"
    );
    let kf = glib::KeyFile::new();
    kf.load_from_data(&data, glib::KeyFileFlags::NONE).ok()?;
    DesktopAppInfo::from_keyfile(&kf)
}

pub fn is_settings(info: &DesktopAppInfo) -> bool {
    info.string(SHELL_APP_KEY).as_deref() == Some("settings")
}

fn is_inspector(info: &DesktopAppInfo) -> bool {
    info.string(SHELL_APP_KEY).as_deref() == Some("inspector")
}

/// Resolve a window class to app info, including OkShell's own windows.
pub fn app_info_for_class(class: &str) -> Option<DesktopAppInfo> {
    match class {
        SETTINGS_CLASS => settings_app_info(),
        INSPECTOR_CLASS => inspector_app_info(),
        _ => find_app_info(class),
    }
}

/// Stable id for launcher/dock entries. Keyfile-built entries return `None` from `id()`,
/// so use this everywhere instead of `info.id()`.
pub fn launcher_id(info: &DesktopAppInfo) -> Option<GString> {
    if is_settings(info) {
        Some(GString::from(SETTINGS_ID))
    } else if is_inspector(info) {
        Some(GString::from(INSPECTOR_ID))
    } else {
        info.id()
    }
}

/// Best guess at the window class an app will use, for pinning an app that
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

/// Window class to hand to `set_icon` so the settings entry uses the settings icon path.
pub fn icon_class(info: &DesktopAppInfo) -> Option<String> {
    is_settings(info).then(|| SETTINGS_CLASS.to_string())
}

pub fn launch(info: &DesktopAppInfo) {
    if is_settings(info) {
        okshell_settings::open_settings();
    } else if is_inspector(info) {
        open_inspector();
    } else {
        launch_detached(info);
    }
}

/// Opens the GTK inspector under its own window class.
///
/// GTK gives the inspector no app id, so on Wayland it takes the program name, just
/// like the settings window, and the dock can't tell the two apart. The name is only
/// read while the window is being mapped, which happens before
/// `set_interactive_debugging` returns, so it can be put back right after.
pub fn open_inspector() {
    let program_name = glib::prgname();
    glib::set_prgname(Some(INSPECTOR_CLASS));
    gtk::Window::set_interactive_debugging(true);
    glib::set_prgname(program_name);
}

/// Closes OkShell's own window directly rather than through the compositor.
/// Returns `true` if `class` was handled.
pub fn close_shell_app(class: &str) -> bool {
    if class != SETTINGS_CLASS {
        return false;
    }
    okshell_settings::close_settings();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_windows_have_their_own_entries() {
        let settings = app_info_for_class(SETTINGS_CLASS).unwrap();
        assert!(is_settings(&settings) && !is_inspector(&settings));
        assert_eq!(settings.name(), "OkShell Settings");
        assert_eq!(launcher_id(&settings).as_deref(), Some(SETTINGS_ID));

        let inspector = app_info_for_class(INSPECTOR_CLASS).unwrap();
        assert!(is_inspector(&inspector) && !is_settings(&inspector));
        assert_eq!(inspector.name(), "GTK Inspector");
        assert_eq!(launcher_id(&inspector).as_deref(), Some(INSPECTOR_ID));
    }
}
