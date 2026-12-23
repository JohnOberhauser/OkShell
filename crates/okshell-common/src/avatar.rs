//! A round user avatar, shown the same way everywhere.

use relm4::gtk::{self, gdk, gdk_pixbuf, gio, glib, prelude::*};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Decoded larger than shown, so the avatar stays sharp on scaled outputs.
const DECODE_SCALE: i32 = 3;
/// Side of the square saved by [`save_avatar`].
const SAVED_SIZE: i32 = 512;

/// The user's picture in a circle, or the first letter of their name.
#[derive(Debug, Clone)]
pub struct Avatar {
    root: gtk::Box,
    image: gtk::Image,
    initial: gtk::Label,
    size: i32,
    /// Counts loads, so a slow older one can't replace a newer one.
    generation: Rc<Cell<u64>>,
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

        Self {
            root,
            image,
            initial,
            size,
            generation: Rc::default(),
        }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// Shows the picture at `path`, or the letter if it can't be loaded.
    pub fn set_user(&self, name: &str, path: Option<PathBuf>) {
        self.initial.set_label(&initial(name));

        let generation = self.generation.get() + 1;
        self.generation.set(generation);

        let this = self.clone();
        glib::spawn_future_local(async move {
            let texture = match path {
                Some(path) => load(path, this.size * DECODE_SCALE).await,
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
async fn load(path: PathBuf, size: i32) -> Option<gdk::MemoryTexture> {
    gio::spawn_blocking(move || {
        let pixbuf = square_pixbuf(&path, size).ok()?;
        let format = if pixbuf.has_alpha() {
            gdk::MemoryFormat::R8g8b8a8
        } else {
            gdk::MemoryFormat::R8g8b8
        };
        Some(gdk::MemoryTexture::new(
            pixbuf.width(),
            pixbuf.height(),
            format,
            &pixbuf.pixel_bytes()?,
            pixbuf.rowstride() as usize,
        ))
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
