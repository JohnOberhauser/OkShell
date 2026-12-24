//! A round user avatar, shown the same way everywhere.

use crate::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{ThemeStoreFields, Themes};
use okshell_image::lut::{apply_theme_filter_to_pixbuf, rgba_to_texture};
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::{self, gdk, gdk_pixbuf, gio, glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Decoded larger than shown, so the avatar stays sharp on scaled outputs.
const DECODE_SCALE: i32 = 3;
/// Side of the square saved by [`save_avatar`].
const SAVED_SIZE: i32 = 512;

/// The user's picture in a circle, or the first letter of their name. The picture
/// is tinted to the color scheme if that's turned on, and follows its changes.
#[derive(Debug)]
pub struct Avatar {
    inner: Rc<Inner>,
    _effects: EffectScope,
}

#[derive(Debug)]
struct Inner {
    root: gtk::Box,
    image: gtk::Image,
    initial: gtk::Label,
    size: i32,
    /// Counts loads, so a slow older one can't replace a newer one.
    generation: Cell<u64>,
    path: RefCell<Option<PathBuf>>,
}

impl Avatar {
    /// `initial_class` is the label class for the letter, to suit `size`.
    pub fn new(size: i32, initial_class: &str) -> Self {
        let image = gtk::Image::new();
        image.set_pixel_size(size);
        image.set_visible(false);

        let initial = gtk::Label::new(None);
        initial.set_css_classes(&[initial_class, "user-avatar-initial"]);
        initial.set_hexpand(true);

        let root = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        root.add_css_class("user-avatar");
        root.set_overflow(gtk::Overflow::Hidden);
        root.set_size_request(size, size);
        // Set explicitly, or the initial's hexpand would propagate up here.
        root.set_hexpand(false);
        root.set_halign(gtk::Align::Start);
        root.set_valign(gtk::Align::Center);
        root.append(&image);
        root.append(&initial);

        let inner = Rc::new(Inner {
            root,
            image,
            initial,
            size,
            generation: Cell::default(),
            path: RefCell::default(),
        });

        let mut effects = EffectScope::new();
        let weak = Rc::downgrade(&inner);
        effects.push(move |previous| {
            let theme = config_manager().config().theme();
            theme.clone().avatar_theme_filter().get();
            custom_themes().track(&theme.theme().get());

            // Nothing changed yet on the first run.
            if previous.is_some()
                && let Some(inner) = weak.upgrade()
            {
                inner.reload();
            }
        });

        Self {
            inner,
            _effects: effects,
        }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.inner.root
    }

    /// Shows the picture at `path`, or the letter if it can't be loaded.
    pub fn set_user(&self, name: &str, path: Option<PathBuf>) {
        self.inner.initial.set_label(&initial(name));
        self.inner.path.replace(path);
        self.inner.reload();
    }
}

impl Inner {
    fn reload(self: &Rc<Self>) {
        let path = self.path.borrow().clone();
        let filter = filter_theme();

        let generation = self.generation.get() + 1;
        self.generation.set(generation);

        let this = self.clone();
        glib::spawn_future_local(async move {
            let texture = match path {
                Some(path) => load(path, this.size * DECODE_SCALE, filter).await,
                None => None,
            };
            if this.generation.get() == generation {
                this.image.set_visible(texture.is_some());
                this.initial.set_visible(texture.is_none());
                this.image.set_paintable(texture.as_ref());
            }
        });
    }
}

/// The color scheme to tint the picture to, if that's turned on.
fn filter_theme() -> Option<Themes> {
    let theme = config_manager().config().theme();
    theme
        .clone()
        .avatar_theme_filter()
        .get_untracked()
        .then(|| theme.theme().get_untracked())
}

/// Saves the image at `source` as a square PNG fit for an avatar. Blocks.
pub fn save_avatar(source: &Path, dest: &Path) -> Result<(), glib::Error> {
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|err| glib::Error::new(gio::IOErrorEnum::Failed, &err.to_string()))?;
    }
    square_pixbuf(source, SAVED_SIZE)?.savev(dest, "png", &[])
}

fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

/// The image's centered square, scaled down to `size` if it's larger.
fn square_pixbuf(path: &Path, size: i32) -> Result<gdk_pixbuf::Pixbuf, glib::Error> {
    let unsupported = || glib::Error::new(gio::IOErrorEnum::NotSupported, "not a supported image");

    let (_, width, height) = gdk_pixbuf::Pixbuf::file_info(path).ok_or_else(unsupported)?;
    let size = size.min(width).min(height);
    // Scale the shorter side to the target; -1 keeps the aspect ratio.
    let (scaled_width, scaled_height) = if width < height {
        (size, -1)
    } else {
        (-1, size)
    };
    let pixbuf = gdk_pixbuf::Pixbuf::from_file_at_scale(path, scaled_width, scaled_height, true)?;
    // Photos from phones are often stored sideways.
    let pixbuf = pixbuf.apply_embedded_orientation().unwrap_or(pixbuf);

    let side = pixbuf.width().min(pixbuf.height());
    // A subpixbuf shares its parent's pixels; copy to get only the square.
    pixbuf
        .new_subpixbuf(
            (pixbuf.width() - side) / 2,
            (pixbuf.height() - side) / 2,
            side,
            side,
        )
        .copy()
        .ok_or_else(unsupported)
}

/// Decodes on a worker thread. `None` if the image is missing or unreadable.
async fn load(path: PathBuf, size: i32, filter: Option<Themes>) -> Option<gdk::Texture> {
    gio::spawn_blocking(move || {
        let pixbuf = square_pixbuf(&path, size).ok()?;

        // Dynamic color schemes can't be used as a filter; the picture stays as it is.
        if let Some(tinted) =
            filter.and_then(|theme| apply_theme_filter_to_pixbuf(&pixbuf, &theme, 1.0, 1.0, None))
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
    })
    .await
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_is_the_uppercased_first_letter() {
        assert_eq!(initial("sam"), "S");
        assert_eq!(initial("élan"), "É");
        assert_eq!(initial(""), "");
    }

    #[test]
    fn saved_avatars_are_centered_squares() {
        let dir = std::env::temp_dir().join(format!("okshell-avatar-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (source, dest) = (dir.join("in.png"), dir.join("sub/out.png"));

        // Red with a blue square in the middle.
        let wide =
            gdk_pixbuf::Pixbuf::new(gdk_pixbuf::Colorspace::Rgb, false, 8, 300, 100).unwrap();
        wide.fill(0xff0000ff);
        wide.new_subpixbuf(100, 0, 100, 100).fill(0x0000ffff);
        wide.savev(&source, "png", &[]).unwrap();

        save_avatar(&source, &dest).unwrap();
        let saved = gdk_pixbuf::Pixbuf::from_file(&dest).unwrap();
        let first_pixel = saved.read_pixel_bytes()[..3].to_vec();
        let missing = save_avatar(&dir.join("missing.png"), &dest);
        std::fs::remove_dir_all(&dir).unwrap();

        assert_eq!((saved.width(), saved.height()), (100, 100));
        assert_eq!(first_pixel, [0, 0, 255]);
        assert!(missing.is_err());
    }
}
