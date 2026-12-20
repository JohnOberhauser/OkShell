use reactive_graph::prelude::{ReadUntracked, Update};
use reactive_stores::{ArcStore, Patch, Store};
use relm4::gtk::glib;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq, Store)]
pub struct PinnedAppsState {
    pub apps: Vec<PinnedApp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Patch)]
pub struct PinnedApp {
    pub desktop_id: String,
    pub hyprland_class: String,
}

static PINNED_APPS: LazyLock<ArcStore<PinnedAppsState>> = LazyLock::new(|| {
    ArcStore::new(PinnedAppsState {
        apps: load_pinned_apps(),
    })
});

pub fn pinned_apps_store() -> ArcStore<PinnedAppsState> {
    PINNED_APPS.clone()
}

/// Pin an app. Ignored if the desktop id is empty (it couldn't be reloaded from disk) or if
/// the desktop id or Hyprland class is already pinned: the dock keys items by class, so two
/// pins sharing a class would collide.
pub fn pin_app(app: PinnedApp) {
    if app.desktop_id.trim().is_empty() || app.hyprland_class.trim().is_empty() {
        return;
    }
    let store = pinned_apps_store();
    if store
        .read_untracked()
        .apps
        .iter()
        .any(|a| a.desktop_id == app.desktop_id || a.hyprland_class == app.hyprland_class)
    {
        return;
    }
    store.update(|s| s.apps.push(app));
    persist();
}

pub fn unpin_app(desktop_id: &str) {
    let store = pinned_apps_store();
    let len_before = store.read_untracked().apps.len();
    store.update(|s| s.apps.retain(|a| a.desktop_id != desktop_id));
    let changed = store.read_untracked().apps.len() != len_before;
    if changed {
        persist();
    }
}

/// Unpin whatever is pinned under this Hyprland class. The dock uses this: its items are keyed
/// by class, and resolving the class back to a desktop id can land on a different entry than
/// the one that was pinned.
pub fn unpin_class(hyprland_class: &str) {
    let store = pinned_apps_store();
    let len_before = store.read_untracked().apps.len();
    store.update(|s| s.apps.retain(|a| a.hyprland_class != hyprland_class));
    if store.read_untracked().apps.len() != len_before {
        persist();
    }
}

/// Reorder pinned apps to follow `classes` (e.g. after a drag and drop in the dock) and save.
/// Pins whose class isn't listed keep their relative order, after the listed ones.
pub fn reorder_pinned(classes: &[String]) {
    let store = pinned_apps_store();
    let current = store.read_untracked().apps.clone();
    let position = |app: &PinnedApp| {
        classes
            .iter()
            .position(|c| *c == app.hyprland_class)
            .unwrap_or(usize::MAX)
    };
    let mut reordered = current.clone();
    // Stable sort, so unlisted pins keep their order.
    reordered.sort_by_key(position);
    if reordered != current {
        store.update(|s| s.apps = reordered);
        persist();
    }
}

/// Replace the stored Hyprland class of a pinned app, e.g. when the class guessed at
/// pin time turns out not to match the app's real windows.
pub fn set_pinned_class(desktop_id: &str, hyprland_class: &str) {
    let store = pinned_apps_store();
    let needs_update = store
        .read_untracked()
        .apps
        .iter()
        .any(|a| a.desktop_id == desktop_id && a.hyprland_class != hyprland_class);
    if !needs_update {
        return;
    }
    store.update(|s| {
        for app in s.apps.iter_mut().filter(|a| a.desktop_id == desktop_id) {
            app.hyprland_class = hyprland_class.to_string();
        }
    });
    persist();
}

fn persist() {
    let apps = pinned_apps_store().read_untracked().apps.clone();
    if let Err(e) = save_pinned_apps(&apps) {
        eprintln!("Failed to save pinned apps: {e}");
    }
}

fn pinned_apps_path() -> PathBuf {
    glib::user_cache_dir()
        .join("okshell")
        .join("pinned_apps.txt")
}

fn load_pinned_apps() -> Vec<PinnedApp> {
    let path = pinned_apps_path();
    // Read whole and decode lossily: a bad line must not cut off the lines after it, or the
    // next save would write the truncated list back.
    match fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(PinnedApp::from_line)
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn save_pinned_apps(apps: &[PinnedApp]) -> std::io::Result<()> {
    let path = pinned_apps_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::File::create(&path)?;
    for app in apps {
        writeln!(file, "{}", app.to_line())?;
    }
    Ok(())
}

impl PinnedApp {
    fn to_line(&self) -> String {
        format!("{}\t{}", self.desktop_id, self.hyprland_class)
    }

    fn from_line(line: &str) -> Option<Self> {
        let mut parts = line.splitn(2, '\t');
        let desktop_id = parts.next()?.trim().to_string();
        let hyprland_class = parts.next()?.trim().to_string();
        if desktop_id.is_empty() || hyprland_class.is_empty() {
            return None;
        }
        Some(Self {
            desktop_id,
            hyprland_class,
        })
    }
}
