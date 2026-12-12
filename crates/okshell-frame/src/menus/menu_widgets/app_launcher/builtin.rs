use gio_unix::DesktopAppInfo;
use okshell_utils::launch::launch_detached;
use relm4::gtk::glib::{self, GString};
use relm4::gtk::prelude::AppInfoExt;

const BUILTIN_KEY: &str = "X-OkShell-Builtin";
const SETTINGS_ID: &str = "okshell-settings.desktop";

/// An in-memory desktop entry for OkShell's settings window.
pub(crate) fn settings_app_info() -> Option<DesktopAppInfo> {
    // Exec is required for GIO to accept the entry, but it is never run:
    // `launch()` intercepts this entry and calls `open_settings()` instead.
    let data = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=OkShell Settings\n\
         Comment=Configure OkShell\n\
         Exec=okshell\n\
         Icon=preferences-system\n\
         {BUILTIN_KEY}=settings\n"
    );
    let kf = glib::KeyFile::new();
    kf.load_from_data(&data, glib::KeyFileFlags::NONE).ok()?;
    DesktopAppInfo::from_keyfile(&kf)
}

pub(crate) fn is_settings(info: &DesktopAppInfo) -> bool {
    info.string(BUILTIN_KEY).as_deref() == Some("settings")
}

/// Stable id for launcher entries. Keyfile-built entries return `None` from `id()`,
/// so use this everywhere instead of `info.id()`.
pub(crate) fn launcher_id(info: &DesktopAppInfo) -> Option<GString> {
    if is_settings(info) {
        Some(GString::from(SETTINGS_ID))
    } else {
        info.id()
    }
}

/// Hyprland class to hand to `set_icon` so the settings entry uses the settings icon path.
pub(crate) fn icon_class(info: &DesktopAppInfo) -> Option<String> {
    is_settings(info).then(|| "okshell".to_string())
}

pub(crate) fn launch(info: &DesktopAppInfo) {
    if is_settings(info) {
        // Adjust this path to wherever `open_settings` lives.
        okshell_settings::open_settings();
    } else {
        launch_detached(info);
    }
}
