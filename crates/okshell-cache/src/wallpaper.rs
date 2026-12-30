use okshell_config::config_manager::config_manager;
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{ThemeStoreFields, Themes};
use okshell_config::schema::wallpaper::WallpaperStoreFields;
use okshell_image::lut::{apply_theme_filter, has_clut, theme_hald_clut};
use okshell_image::video::{is_video_file, save_first_frame};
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
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::SystemTime;
use tracing::{info, warn};

// ── Cache paths ──────────────────────────────────────────────────────────────

fn cache_dir() -> PathBuf {
    glib::user_cache_dir().join("okshell")
}

/// The original wallpaper as provided by the user (raw bytes, any format). For an
/// animated wallpaper, this is its first frame.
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

/// Holds copies of animated wallpapers with the theme filter applied.
pub fn filtered_videos_dir() -> PathBuf {
    cache_dir().join("filtered_wallpapers")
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

/// The animation of the current wallpaper.
#[derive(Debug)]
pub struct WallpaperVideo {
    /// The file chosen by the user. It isn't copied, so it may no longer exist.
    pub path: PathBuf,
    /// Hald CLUT to recolor the frames with, if the theme filter is on.
    pub clut: Option<Vec<u8>>,
}

struct WallpaperInner {
    /// Cancels the running `refilter`.
    cancel_token: Arc<AtomicBool>,
    /// Cancels a change to an animated wallpaper whose first frame isn't ready.
    change_token: Arc<AtomicBool>,
    /// The video that the file at `source_path` was taken from.
    source_video: Option<PathBuf>,
    texture: Option<gdk::Texture>,
    /// Belongs to `texture`, which is its first frame.
    video: Option<Arc<WallpaperVideo>>,
}

impl WallpaperInner {
    /// Makes sure that no earlier change finishes after the one that starts now.
    fn start_change(&mut self) -> Arc<AtomicBool> {
        replace_token(&mut self.change_token)
    }
}

/// Cancels the work that uses `token` and returns a new one.
fn replace_token(token: &mut Arc<AtomicBool>) -> Arc<AtomicBool> {
    token.store(true, Ordering::Relaxed);
    *token = Arc::new(AtomicBool::new(false));
    token.clone()
}

static WALLPAPER: LazyLock<ArcStore<WallpaperState>> =
    LazyLock::new(|| ArcStore::new(WallpaperState { revision: 0 }));

static WALLPAPER_INNER: LazyLock<Mutex<WallpaperInner>> = LazyLock::new(|| {
    // Load persisted image from disk if available
    let texture = load_from_disk().map(|image| image.texture());

    // React to changes of the theme and the filter settings. This is one effect
    // because each effect also runs once at startup, and filtering decodes the
    // whole image.
    Effect::new(move |previous: Option<_>| {
        let wallpaper = || config_manager().config().wallpaper();
        let theme = config_manager().config().theme().theme().get();
        // Of a custom theme's file, only the palette matters here.
        let palette = custom_themes().track(&theme).map(|theme| theme.palette);
        let apply = wallpaper().apply_theme_filter().get();
        let strength = wallpaper().theme_filter_strength().get();
        // Without a filter, the theme doesn't matter. Doing nothing then also keeps
        // an animated wallpaper from starting over.
        let filter = should_filter(&theme, apply, strength.get());
        let current = filter.then_some((theme, palette, strength));
        if previous.as_ref() != Some(&current) {
            refilter();
        }
        current
    });

    let has_image = texture.is_some();

    let inner = Mutex::new(WallpaperInner {
        cancel_token: Arc::new(AtomicBool::new(false)),
        change_token: Arc::new(AtomicBool::new(false)),
        source_video: wallpaper_path().filter(|path| is_video_file(path)),
        texture,
        // Set by the `refilter` at startup, which makes the CLUT for it.
        video: None,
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

/// The animation that starts with [`current_wallpaper_texture`], if there is one.
pub fn current_wallpaper_video() -> Option<Arc<WallpaperVideo>> {
    WALLPAPER_INNER.lock().ok()?.video.clone()
}

// ── Public API ───────────────────────────────────────────────────────────────

/// Set a new wallpaper from an image, animated image or video. Copies the image
/// (or the first frame) to the cache dir and applies the current theme filter if
/// enabled.
pub fn set_wallpaper(path: &Path) {
    info!("set wallpaper to {}", path.display());
    let dir = cache_dir();
    fs::create_dir_all(&dir).ok();

    // Recorded even if the copy fails, so that cycling moves on to the next file
    // instead of trying the same one forever.
    if let Err(e) = fs::write(origin_path(), path.as_os_str().as_bytes()) {
        eprintln!("Failed to save wallpaper path: {e}");
    }

    let Ok(mut inner) = WALLPAPER_INNER.lock() else {
        return;
    };
    let cancel_token = inner.start_change();

    if is_video_file(path) {
        drop(inner);
        let path = path.to_path_buf();
        std::thread::spawn(move || set_video_source(path, &cancel_token));
        return;
    }

    if let Err(e) = fs::copy(path, source_path()) {
        eprintln!("Failed to copy wallpaper source: {e}");
        return;
    }
    inner.source_video = None;
    drop(inner);

    refilter();
}

/// Makes `video` the wallpaper once its first frame is decoded.
fn set_video_source(video: PathBuf, cancel_token: &AtomicBool) {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let first_frame = cache_dir().join(format!("wallpaper_first_frame_{id}"));

    let decoding = DECODING.lock().unwrap_or_else(PoisonError::into_inner);
    if cancel_token.load(Ordering::Relaxed) {
        return;
    }
    let mut changed = false;
    if save_first_frame(&video, &first_frame)
        && let Ok(mut inner) = WALLPAPER_INNER.lock()
        && !cancel_token.load(Ordering::Relaxed)
    {
        match fs::rename(&first_frame, source_path()) {
            Ok(()) => {
                inner.source_video = Some(video);
                changed = true;
            }
            Err(e) => warn!("Failed to save the wallpaper's first frame: {e}"),
        }
    }

    drop(decoding);

    if changed {
        refilter();
    } else {
        fs::remove_file(&first_frame).ok();
    }
}

/// Clear the wallpaper entirely.
pub fn clear_wallpaper() {
    if let Ok(mut inner) = WALLPAPER_INNER.lock() {
        // Nothing that's still running may bring the wallpaper back.
        inner.start_change();
        replace_token(&mut inner.cancel_token);
        inner.source_video = None;
        inner.texture = None;
        inner.video = None;
        fs::remove_file(source_path()).ok();
        fs::remove_file(display_cache_path()).ok();
        fs::remove_file(origin_path()).ok();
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

fn should_filter(theme: &Themes, apply: bool, strength: f64) -> bool {
    apply && strength != 0.0 && has_clut(theme)
}

/// Held while decoding a wallpaper. Large ones take a lot of memory, and dragging the
/// strength slider asks for a new one much faster than they are done.
static DECODING: Mutex<()> = Mutex::new(());

fn refilter() {
    let source = source_path();
    if !source.exists() {
        return;
    }

    if let Ok(mut inner) = WALLPAPER_INNER.lock() {
        let cancel_token = replace_token(&mut inner.cancel_token);
        let source_video = inner.source_video.clone();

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

        let should_filter = should_filter(&theme, apply, strength);

        std::thread::spawn(move || {
            let _decoding = DECODING.lock().unwrap_or_else(PoisonError::into_inner);
            // Usually, there's a newer request after waiting.
            if cancel_token.load(Ordering::Relaxed) {
                return;
            }

            let result = if should_filter {
                apply_theme_filter(&source, &theme, strength, 1.0, None, &cancel_token)
                    .map(|remap| WallpaperImage::new(remap.buf, remap.width, remap.height))
            } else {
                decode_source(&source)
            };

            let video = source_video.map(|path| {
                let clut = should_filter.then(|| theme_hald_clut(&theme, strength));
                Arc::new(WallpaperVideo {
                    path,
                    clut: clut.flatten(),
                })
            });

            if let Some(image) = result {
                // Store in memory
                if let Ok(mut inner) = WALLPAPER_INNER.lock() {
                    // Checked while locked, so an outdated result never replaces
                    // a newer one.
                    if cancel_token.load(Ordering::Relaxed) {
                        return;
                    }
                    inner.texture = Some(image.texture());
                    inner.video = video;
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
