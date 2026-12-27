use okshell_config::config_manager::config_manager;
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::ThemeStoreFields;
use okshell_config::schema::wallpaper::WallpaperStoreFields;
use okshell_image::lut::{apply_theme_filter, has_clut};
use reactive_graph::effect::Effect;
use reactive_graph::prelude::{Get, GetUntracked, Update};
use reactive_stores::{ArcStore, Store};
use relm4::gtk::prelude::Cast;
use relm4::gtk::{gdk, glib};
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::SystemTime;
use tracing::info;

// ── Cache paths ──────────────────────────────────────────────────────────────

fn cache_dir() -> PathBuf {
    glib::user_cache_dir().join("okshell")
}

/// The original wallpaper as provided by the user (raw bytes, any format).
pub fn source_path() -> PathBuf {
    cache_dir().join("wallpaper_source")
}

/// Holds the path the current wallpaper was set from. Written on every change,
/// so its modification time is when the wallpaper was last changed.
fn origin_path() -> PathBuf {
    cache_dir().join("wallpaper_path")
}

/// Persisted display wallpaper on disk: [u32 width][u32 height][RGBA pixels]
fn display_cache_path() -> PathBuf {
    cache_dir().join("wallpaper.raw")
}

// ── In-memory wallpaper ──────────────────────────────────────────────────────

/// Decoded RGBA pixels. `Bytes` is reference counted, so the texture made from
/// it uses the same memory.
struct WallpaperImage {
    bytes: glib::Bytes,
    width: u32,
    height: u32,
}

impl WallpaperImage {
    fn new(buf: Vec<u8>, width: u32, height: u32) -> Self {
        Self {
            bytes: glib::Bytes::from_owned(buf),
            width,
            height,
        }
    }

    fn texture(&self) -> gdk::Texture {
        gdk::MemoryTexture::new(
            self.width as i32,
            self.height as i32,
            gdk::MemoryFormat::R8g8b8a8,
            &self.bytes,
            self.width as usize * 4,
        )
        .upcast()
    }
}

// ── Store ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Store)]
pub struct WallpaperState {
    /// Monotonic counter bumped every time the wallpaper is updated.
    /// Consumers watch this to know when to reload.
    pub revision: u64,
}

struct WallpaperInner {
    cancel_token: Arc<AtomicBool>,
    texture: Option<gdk::Texture>,
}

static WALLPAPER: LazyLock<ArcStore<WallpaperState>> =
    LazyLock::new(|| ArcStore::new(WallpaperState { revision: 0 }));

static WALLPAPER_INNER: LazyLock<std::sync::Mutex<WallpaperInner>> = LazyLock::new(|| {
    // Load persisted image from disk if available
    let texture = load_from_disk().map(|image| image.texture());

    // React to theme changes
    Effect::new(move |previous: Option<_>| {
        let theme = config_manager().config().theme().theme().get();
        // Of a custom theme's file, only the palette matters here.
        let palette = custom_themes().track(&theme).map(|theme| theme.palette);
        let current = (theme, palette);
        if previous.as_ref() != Some(&current) {
            refilter();
        }
        current
    });

    // React to filter toggle
    Effect::new(move |_| {
        let _apply = config_manager()
            .config()
            .wallpaper()
            .apply_theme_filter()
            .get();
        refilter();
    });

    // React to filter strength changes
    Effect::new(move |_| {
        let _strength = config_manager()
            .config()
            .wallpaper()
            .theme_filter_strength()
            .get();
        refilter();
    });

    let has_image = texture.is_some();

    let inner = std::sync::Mutex::new(WallpaperInner {
        cancel_token: Arc::new(AtomicBool::new(false)),
        texture,
    });

    // If we loaded a persisted image, bump revision so consumers pick it up
    if has_image {
        WALLPAPER.update(|s| s.revision = 1);
    }

    inner
});

pub fn wallpaper_store() -> ArcStore<WallpaperState> {
    // Ensure effects are initialized
    let _ = &*WALLPAPER_INNER;
    WALLPAPER.clone()
}

/// The current wallpaper, if any. Every caller gets the same texture, so its
/// pixels are in memory only once however many windows show it.
pub fn current_wallpaper_texture() -> Option<gdk::Texture> {
    WALLPAPER_INNER.lock().ok()?.texture.clone()
}

// ── Public API ───────────────────────────────────────────────────────────────

/// Set a new wallpaper from a source image. Copies it to the cache dir
/// and applies the current theme filter if enabled.
pub fn set_wallpaper(path: &Path) {
    info!("set wallpaper to {}", path.display());
    let dir = cache_dir();
    fs::create_dir_all(&dir).ok();

    // Recorded even if the copy fails, so that cycling moves on to the next file
    // instead of trying the same one forever.
    if let Err(e) = fs::write(origin_path(), path.as_os_str().as_bytes()) {
        eprintln!("Failed to save wallpaper path: {e}");
    }

    if let Err(e) = fs::copy(path, source_path()) {
        eprintln!("Failed to copy wallpaper source: {e}");
        return;
    }

    refilter();
}

/// Clear the wallpaper entirely.
pub fn clear_wallpaper() {
    fs::remove_file(source_path()).ok();
    fs::remove_file(display_cache_path()).ok();
    fs::remove_file(origin_path()).ok();
    if let Ok(mut inner) = WALLPAPER_INNER.lock() {
        inner.texture = None;
    }
    bump_revision();
}

/// Returns true if a wallpaper is currently set.
pub fn has_wallpaper() -> bool {
    source_path().exists()
}

/// The file the current wallpaper was set from. It may no longer exist.
pub fn wallpaper_path() -> Option<PathBuf> {
    let bytes = fs::read(origin_path()).ok()?;
    Some(PathBuf::from(OsString::from_vec(bytes)))
}

/// When the wallpaper was last changed, if known.
pub fn wallpaper_changed_at() -> Option<SystemTime> {
    fs::metadata(origin_path()).ok()?.modified().ok()
}

// ── Internal ─────────────────────────────────────────────────────────────────

fn refilter() {
    let source = source_path();
    if !source.exists() {
        return;
    }

    if let Ok(mut inner) = WALLPAPER_INNER.lock() {
        inner.cancel_token.store(true, Ordering::Relaxed);
        let new_token = Arc::new(AtomicBool::new(false));
        inner.cancel_token = new_token.clone();

        let cancel_token = new_token;

        let theme = config_manager().config().theme().theme().get_untracked();
        let apply = config_manager()
            .config()
            .wallpaper()
            .apply_theme_filter()
            .get_untracked();
        let strength = config_manager()
            .config()
            .wallpaper()
            .theme_filter_strength()
            .get_untracked()
            .get();

        let should_filter = apply && strength != 0.0 && has_clut(&theme);

        std::thread::spawn(move || {
            let result = if should_filter {
                apply_theme_filter(&source, &theme, strength, 1.0, None, &cancel_token)
                    .map(|remap| WallpaperImage::new(remap.buf, remap.width, remap.height))
            } else if !cancel_token.load(Ordering::Relaxed) {
                decode_source(&source)
            } else {
                None
            };

            if cancel_token.load(Ordering::Relaxed) {
                return;
            }

            if let Some(image) = result {
                // Store in memory
                if let Ok(mut inner) = WALLPAPER_INNER.lock() {
                    inner.texture = Some(image.texture());
                }

                glib::idle_add_once(|| {
                    bump_revision();
                });

                // Persist to disk in background (cheap — just a write)
                persist_to_disk(&image);
            }
        });
    }
}

/// Decode any image format into an RGBA WallpaperImage.
fn decode_source(path: &Path) -> Option<WallpaperImage> {
    let img = okshell_image::lut::decode_pixbuf_rgba(path)?;
    let (width, height) = img.dimensions();
    Some(WallpaperImage::new(img.into_raw(), width, height))
}

// ── Disk persistence ─────────────────────────────────────────────────────────
// Format: [u32 LE width][u32 LE height][width*height*4 bytes RGBA]

fn persist_to_disk(image: &WallpaperImage) {
    let path = display_cache_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).ok();
    }
    let mut file = match fs::File::create(&path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Failed to persist wallpaper: {e}");
            return;
        }
    };
    file.write_all(&image.width.to_le_bytes()).ok();
    file.write_all(&image.height.to_le_bytes()).ok();
    file.write_all(&image.bytes).ok();
}

fn load_from_disk() -> Option<WallpaperImage> {
    let path = display_cache_path();
    let mut file = fs::File::open(&path).ok()?;

    let mut header = [0u8; 8];
    file.read_exact(&mut header).ok()?;
    let width = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
    let height = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);

    let expected_len = (width as usize) * (height as usize) * 4;
    let mut buf = vec![0u8; expected_len];
    file.read_exact(&mut buf).ok()?;

    Some(WallpaperImage::new(buf, width, height))
}

fn bump_revision() {
    info!("bumping revision");
    WALLPAPER.update(|s| s.revision += 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use relm4::gtk::prelude::TextureExt;

    // Also checks that a texture can be made before GTK is initialized, which
    // is when the persisted wallpaper is loaded.
    #[test]
    fn texture_shows_the_decoded_pixels() {
        let pixels: Vec<u8> = (0..3 * 2).flat_map(|i| [i, i * 2, i * 3, 255]).collect();
        let texture = WallpaperImage::new(pixels.clone(), 3, 2).texture();
        assert_eq!((texture.width(), texture.height()), (3, 2));

        let mut downloader = gdk::TextureDownloader::new(&texture);
        downloader.set_format(gdk::MemoryFormat::R8g8b8a8);
        let (bytes, stride) = downloader.download_bytes();
        assert_eq!(stride, 3 * 4);
        assert_eq!(&bytes[..], &pixels[..]);
    }
}
