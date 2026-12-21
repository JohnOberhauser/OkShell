use crate::app_icon::icon_index::IconIndex;
use gio_unix::DesktopAppInfo;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{ThemeStoreFields, Themes};
use okshell_image::lut::{Monochrome, apply_theme_filter, embedded_clut, rgba_to_texture};
use okshell_matugen::static_theme_mapping::static_theme;
use reactive_graph::prelude::GetUntracked;
use relm4::gtk;
use relm4::gtk::prelude::{AppInfoExt, Cast, FileExt};
use relm4::gtk::{gio, glib};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

/// Names tried in the icon theme for okshell's own windows, in priority order.
const SETTINGS_ICON_CANDIDATES: &[&str] = &[
    "org.gnome.Settings",
    "preferences-system",
    "systemsettings",
    "preferences-desktop",
    "settings",
];

#[derive(Clone, Copy)]
struct FilterParams {
    should_recolor: bool,
    color_theme: Themes,
    filter_strength: f64,
    monochrome: Option<Monochrome>,
    contrast_strength: f64,
}

pub fn set_icon(
    app_info: &Option<DesktopAppInfo>,
    hyprland_class: &Option<String>,
    image: &gtk::Image,
    theme: String,
    color_theme: &Themes,
    apply_filter: bool,
    filter_strength: f64,
    monochrome_strength: f64,
    contrast_strength: f64,
) {
    let should_recolor = apply_filter && embedded_clut(color_theme).is_some();
    let monochrome = (should_recolor && monochrome_strength > 0.0).then(|| Monochrome {
        strength: monochrome_strength,
        tint: text_color(color_theme),
    });
    let filter = FilterParams {
        should_recolor,
        color_theme: *color_theme,
        filter_strength,
        monochrome,
        contrast_strength,
    };

    if hyprland_class.as_deref() == Some("okshell") {
        let candidates = SETTINGS_ICON_CANDIDATES
            .iter()
            .map(|s| s.to_string())
            .collect();
        // Falls back to the bundled "settings" icon if the theme has none of these
        load_icon(image.clone(), theme, candidates, None, "settings", filter);
        return;
    }

    let Some(app) = app_info else {
        image.set_icon_name(Some("application-x-executable"));
        return;
    };
    let Some(icon) = app.icon() else {
        image.set_icon_name(Some("application-x-executable"));
        return;
    };

    let file_icon_path = icon
        .downcast_ref::<gio::FileIcon>()
        .and_then(|fi| fi.file().path());
    let candidates = resolve_icon_candidates(&icon, hyprland_class);

    load_icon(
        image.clone(),
        theme,
        candidates,
        file_icon_path,
        "application-x-executable",
        filter,
    );
}

/// The theme's text color, including the user's override. White for themes
/// without fixed colors.
fn text_color(theme: &Themes) -> [u8; 3] {
    let overrides = config_manager()
        .config()
        .theme()
        .overrides()
        .get_untracked();
    static_theme(theme, &overrides, None)
        .map(|t| {
            let rgb = t.colors.on_surface.default.as_rgb();
            [rgb.0, rgb.1, rgb.2]
        })
        .unwrap_or([255, 255, 255])
}

fn load_icon(
    image: gtk::Image,
    theme: String,
    candidates: Vec<String>,
    file_icon_path: Option<PathBuf>,
    fallback_icon_name: &'static str,
    filter: FilterParams,
) {
    glib::spawn_future_local(async move {
        let path = gio::spawn_blocking(move || {
            let index = IconIndex::get_or_build(&theme);
            candidates
                .iter()
                .find_map(|name| index.lookup(name).cloned())
        })
        .await
        .ok()
        .flatten()
        .or(file_icon_path);

        let Some(path) = path else {
            image.set_icon_name(Some(fallback_icon_name));
            return;
        };

        let texture = if filter.should_recolor {
            gio::spawn_blocking(move || {
                let cancel = AtomicBool::new(false);
                apply_theme_filter(
                    &path,
                    &filter.color_theme,
                    filter.filter_strength,
                    filter.contrast_strength,
                    filter.monochrome,
                    &cancel,
                )
                .and_then(|r| rgba_to_texture(&r.buf, r.width, r.height))
            })
            .await
            .ok()
            .flatten()
        } else {
            gio::spawn_blocking(move || gtk::gdk::Texture::from_filename(&path).ok())
                .await
                .ok()
                .flatten()
        };

        match texture {
            Some(t) => image.set_paintable(Some(&t)),
            None => image.set_icon_name(Some(fallback_icon_name)),
        }
    });
}

fn resolve_icon_candidates(icon: &gio::Icon, hyprland_class: &Option<String>) -> Vec<String> {
    let mut candidates = Vec::new();

    // ThemedIcon names (first is primary, rest are fallbacks)
    if let Some(themed) = icon.downcast_ref::<gio::ThemedIcon>() {
        for name in themed.names() {
            let name_string = name.to_string();
            // Some apps like jetbrains IDEs add uuid suffixes to their icons.  Try removing the
            // suffix if it's there.
            if let Some(stripped) = strip_uuid_suffix(&name_string) {
                candidates.push(stripped);
            }
            candidates.push(name_string);
        }
    }

    // FileIcon path walk — derive names from parent directories
    if let Some(file_icon) = icon.downcast_ref::<gio::FileIcon>()
        && let Some(path) = file_icon.file().path()
    {
        let mut dir = path.as_path();
        for _ in 0..4 {
            if let Some(stem) = dir.file_stem().and_then(|s| s.to_str()) {
                candidates.push(stem.to_string());
            }
            match dir.parent() {
                Some(p) => dir = p,
                None => break,
            }
        }
    }

    // Hyprland class
    if let Some(class) = hyprland_class {
        candidates.push(class.to_lowercase());
    }

    candidates
}

fn strip_uuid_suffix(name: &str) -> Option<String> {
    // Match trailing -xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
    let re = regex::Regex::new(r"-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
        .unwrap();
    let stripped = re.replace(name, "");
    if stripped != name {
        Some(stripped.into_owned())
    } else {
        None
    }
}
