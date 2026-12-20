use gio_unix::DesktopAppInfo;
use relm4::gtk::gio;
use relm4::gtk::prelude::{AppInfoExt, Cast};

/// Attempts to find a DesktopAppInfo matching a Hyprland client class name.
///
/// Tries several strategies, in priority order:
/// 1. Direct lookup by desktop ID (e.g., "firefox" -> "firefox.desktop")
/// 2. Case-insensitive match against desktop IDs
/// 3. Case-insensitive match against WM_CLASS / StartupWMClass field
/// 4. Case-insensitive match against app Name
///
/// Every installed app is checked before picking, so a weaker match on one entry can't shadow
/// a stronger match on another (e.g. Krita's many hidden `krita_*.desktop` file-type entries,
/// all named "Krita", shadowing `org.kde.krita.desktop` with `StartupWMClass=krita`).
/// Within each strategy, entries that are shown in menus win over hidden ones.
pub fn find_app_info(class: &str) -> Option<DesktopAppInfo> {
    // 1. Direct lookup (most common case)
    if let Some(app) = DesktopAppInfo::new(&format!("{class}.desktop")) {
        return Some(app);
    }

    // Also try lowercase
    let class_lower = class.to_lowercase();
    if let Some(app) = DesktopAppInfo::new(&format!("{class_lower}.desktop")) {
        return Some(app);
    }

    // Search through all apps. Lower rank is better: strategy * 2, +1 if hidden.
    let mut best: Option<(u8, DesktopAppInfo)> = None;

    for app in gio::AppInfo::all() {
        let Some(desktop) = app.downcast_ref::<DesktopAppInfo>() else {
            continue;
        };

        let strategy = if desktop.id().is_some_and(|id| {
            id.strip_suffix(".desktop")
                .unwrap_or(&id)
                .eq_ignore_ascii_case(class)
        }) {
            // 2. Case-insensitive desktop ID match
            0
        } else if desktop
            .string("StartupWMClass")
            .is_some_and(|wm_class| wm_class.eq_ignore_ascii_case(class))
        {
            // 3. Match against StartupWMClass
            1
        } else if desktop.name().eq_ignore_ascii_case(class) {
            // 4. Exact name match
            2
        } else {
            continue;
        };

        let rank = strategy * 2 + u8::from(!desktop.should_show());
        if best.as_ref().is_none_or(|(best_rank, _)| rank < *best_rank) {
            if rank == 0 {
                return Some(desktop.clone());
            }
            best = Some((rank, desktop.clone()));
        }
    }

    best.map(|(_, app)| app)
}
