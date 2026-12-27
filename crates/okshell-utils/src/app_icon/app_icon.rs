use crate::app_icon::icon_index::IconIndex;
use crate::app_info::find_app_info;
use crate::shell_apps::{INSPECTOR_CLASS, SETTINGS_CLASS};
use gio_unix::DesktopAppInfo;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{ThemeStoreFields, Themes};
use okshell_image::lut::{
    Monochrome, apply_theme_filter, apply_theme_filter_to_pixbuf, has_clut, rgba_to_texture,
};
use okshell_matugen::static_theme_mapping::static_theme;
use reactive_graph::prelude::GetUntracked;
use relm4::gtk;
use relm4::gtk::prelude::{AppInfoExt, Cast, FileExt};
use relm4::gtk::{gdk, gdk_pixbuf, gio, glib};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// Names tried in the icon theme for okshell's settings window, in priority order.
const SETTINGS_ICON_CANDIDATES: &[&str] = &[
    "org.gnome.Settings",
    "preferences-system",
    "systemsettings",
    "preferences-desktop",
    "settings",
];

/// Names tried in the icon theme for the GTK inspector, in priority order.
const INSPECTOR_ICON_CANDIDATES: &[&str] = &[
    "org.gtk.Inspector",
    "applications-development",
    "applications-engineering",
    "applications-utilities",
];

/// How to tint icons to the color scheme.
#[derive(Clone)]
pub(crate) struct FilterParams {
    should_recolor: bool,
    color_theme: Themes,
    filter_strength: f64,
    monochrome: Option<Monochrome>,
    contrast_strength: f64,
}

impl FilterParams {
    pub(crate) fn new(
        color_theme: &Themes,
        apply_filter: bool,
        filter_strength: f64,
        monochrome_strength: f64,
        contrast_strength: f64,
    ) -> Self {
        let should_recolor = apply_filter && has_clut(color_theme);
        let monochrome = (should_recolor && monochrome_strength > 0.0).then(|| Monochrome {
            strength: monochrome_strength,
            tint: text_color(color_theme),
        });
        Self {
            should_recolor,
            color_theme: color_theme.clone(),
            filter_strength,
            monochrome,
            contrast_strength,
        }
    }

    /// The image at `path`, scaled to fit a square of `size` and tinted if the
    /// filter is on. `None` if it's missing or unreadable. Blocks.
    pub(crate) fn load(&self, path: &Path, size: i32) -> Option<gdk::Texture> {
        // Apps choose the path, and opening something like a pipe would hang.
        if !path.is_file() {
            return None;
        }
        let pixbuf = gdk_pixbuf::Pixbuf::from_file_at_scale(path, size, size, true).ok()?;

        if self.should_recolor
            && let Some(tinted) = apply_theme_filter_to_pixbuf(
                &pixbuf,
                &self.color_theme,
                self.filter_strength,
                self.contrast_strength,
                self.monochrome,
            )
        {
            return rgba_to_texture(&tinted.buf, tinted.width, tinted.height);
        }

        let format = if pixbuf.has_alpha() {
            gdk::MemoryFormat::R8g8b8a8
        } else {
            gdk::MemoryFormat::R8g8b8
        };
        let texture = gdk::MemoryTexture::new(
            pixbuf.width(),
            pixbuf.height(),
            format,
            &pixbuf.pixel_bytes()?,
            pixbuf.rowstride() as usize,
        );
        Some(texture.upcast())
    }
}

/// The file for the first of `names` that `theme` has. Blocks.
pub(crate) fn themed_icon_file(theme: &str, names: &[String]) -> Option<PathBuf> {
    let index = IconIndex::get_or_build(theme);
    names.iter().find_map(|name| index.lookup(name).cloned())
}

/// The icon file of the installed app called `app`, which can be a desktop
/// entry, a window class or a plain name. Blocks.
pub(crate) fn app_icon_file(theme: &str, app: &str) -> Option<PathBuf> {
    let icon = find_app_info(app)?.icon()?;
    let file = icon
        .downcast_ref::<gio::FileIcon>()
        .and_then(|icon| icon.file().path());
    themed_icon_file(theme, &resolve_icon_candidates(&icon, &None)).or(file)
}

pub fn set_icon(
    app_info: &Option<DesktopAppInfo>,
    window_class: &Option<String>,
    image: &gtk::Image,
    theme: String,
    color_theme: &Themes,
    apply_filter: bool,
    filter_strength: f64,
    monochrome_strength: f64,
    contrast_strength: f64,
) {
    let filter = FilterParams::new(
        color_theme,
        apply_filter,
        filter_strength,
        monochrome_strength,
        contrast_strength,
    );

    // OkShell's own windows. The last value is a bundled icon, for themes with none of
    // the candidates.
    let shell_icon = match window_class.as_deref() {
        Some(SETTINGS_CLASS) => Some((SETTINGS_ICON_CANDIDATES, "settings")),
        Some(INSPECTOR_CLASS) => Some((INSPECTOR_ICON_CANDIDATES, "system-search-symbolic")),
        _ => None,
    };
    if let Some((candidates, fallback)) = shell_icon {
        let candidates = candidates.iter().map(|s| s.to_string()).collect();
        load_icon(image.clone(), theme, candidates, None, fallback, filter);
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
    let candidates = resolve_icon_candidates(&icon, window_class);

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
        let path = gio::spawn_blocking(move || themed_icon_file(&theme, &candidates))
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

fn resolve_icon_candidates(icon: &gio::Icon, window_class: &Option<String>) -> Vec<String> {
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

    // Window class
    if let Some(class) = window_class {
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

#[cfg(test)]
mod tests {
    use super::*;
    use relm4::gtk::prelude::TextureExt;

    fn center_pixel(texture: &gdk::Texture) -> [u8; 4] {
        let mut downloader = gdk::TextureDownloader::new(texture);
        downloader.set_format(gdk::MemoryFormat::R8g8b8a8);
        let (bytes, stride) = downloader.download_bytes();
        let start = texture.height() as usize / 2 * stride + texture.width() as usize / 2 * 4;
        bytes[start..start + 4].try_into().unwrap()
    }

    fn filter(should_recolor: bool) -> FilterParams {
        FilterParams {
            should_recolor,
            color_theme: Themes::CatppuccinMocha,
            filter_strength: 1.0,
            monochrome: None,
            contrast_strength: 1.0,
        }
    }

    #[test]
    fn loaded_images_fit_the_size_and_are_tinted_only_when_asked() {
        let dir = std::env::temp_dir().join(format!("okshell-load-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("wide.png");
        let wide =
            gdk_pixbuf::Pixbuf::new(gdk_pixbuf::Colorspace::Rgb, false, 8, 400, 200).unwrap();
        wide.fill(0xff0000ff);
        wide.savev(&path, "png", &[]).unwrap();

        let plain = filter(false).load(&path, 100);
        let tinted = filter(true).load(&path, 100);
        let missing = filter(true).load(&dir.join("missing.png"), 100);
        let not_a_file = filter(true).load(&dir, 100);
        std::fs::remove_dir_all(&dir).unwrap();

        let (plain, tinted) = (plain.unwrap(), tinted.unwrap());
        assert_eq!((plain.width(), plain.height()), (100, 50));
        assert_eq!((tinted.width(), tinted.height()), (100, 50));
        assert_eq!(center_pixel(&plain), [255, 0, 0, 255]);
        assert_ne!(center_pixel(&tinted), [255, 0, 0, 255]);
        assert!(missing.is_none());
        assert!(not_a_file.is_none());
    }
}
