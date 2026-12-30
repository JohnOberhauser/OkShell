//! A paintable that plays a video for as long as something holds on to it.

use crate::video_stream::{Frame, VideoStream};
use okshell_cache::wallpaper::WallpaperVideo;
use relm4::gtk::prelude::*;
use relm4::gtk::subclass::prelude::*;
use relm4::gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Weak};
use std::time::Instant;
use tokio::sync::{Notify, mpsc};

glib::wrapper! {
    pub struct VideoPaintable(ObjectSubclass<imp::VideoPaintable>)
        @implements gdk::Paintable;
}

thread_local! {
    /// The latest paintable, so that all monitors share it. Doesn't keep it alive.
    static SHARED: RefCell<(Weak<WallpaperVideo>, glib::WeakRef<VideoPaintable>)> =
        RefCell::default();
}

impl VideoPaintable {
    /// Plays `video`, showing `first_frame` until it's ready. Returns the same
    /// paintable every time for the same video, so it's decoded only once.
    pub fn shared(video: &Arc<WallpaperVideo>, first_frame: &gdk::Texture) -> Self {
        let current = SHARED.with_borrow(|(shared_video, paintable)| {
            let is_same = std::ptr::eq(shared_video.as_ptr(), Arc::as_ptr(video));
            is_same.then(|| paintable.upgrade()).flatten()
        });
        current.unwrap_or_else(|| {
            let paintable = Self::new(video, first_frame);
            SHARED.set((Arc::downgrade(video), paintable.downgrade()));
            paintable
        })
    }

    fn new(video: &Arc<WallpaperVideo>, first_frame: &gdk::Texture) -> Self {
        let paintable: Self = glib::Object::new();
        let imp = paintable.imp();
        imp.size.set((first_frame.width(), first_frame.height()));
        imp.texture.replace(Some(first_frame.clone()));

        let (stream, frames) = VideoStream::start(video.clone(), largest_monitor_size());
        imp.stream.replace(Some(stream));
        // Must not hold a strong reference, or the paintable would never be freed.
        let play = play(paintable.downgrade(), imp.drawn.clone(), frames);
        imp.play_task.replace(Some(glib::spawn_future_local(play)));
        paintable
    }
}

/// Shows each frame when it's due, but only after the one before it was drawn. So
/// while the wallpaper isn't visible, playback and with it the decoder pauses.
async fn play(
    paintable: glib::WeakRef<VideoPaintable>,
    drawn: Rc<Notify>,
    mut frames: mpsc::Receiver<Frame>,
) {
    let color_state = color_state();
    let mut due = Instant::now();
    loop {
        drawn.notified().await;
        let Some(frame) = frames.recv().await else {
            return;
        };
        let now = Instant::now();
        if let Some(wait) = due.checked_duration_since(now) {
            glib::timeout_future(wait).await;
        }
        // Catch up after a short delay, but not after a pause.
        due = (due + frame.duration).max(now);

        let texture = frame_texture(&frame, color_state.as_ref());
        drop(frame);
        let Some(paintable) = paintable.upgrade() else {
            return;
        };
        paintable.imp().texture.replace(Some(texture));
        paintable.invalidate_contents();
    }
}

/// Describes the frames made by [`okshell_image::video::play_command`].
fn color_state() -> Option<gdk::ColorState> {
    let params = gdk::CicpParams::new();
    params.set_color_primaries(1); // BT.709, same as sRGB
    params.set_transfer_function(13); // sRGB, like for the first frame
    params.set_matrix_coefficients(1); // BT.709
    params.set_range(gdk::CicpRange::Narrow);
    params.build_color_state().ok()
}

fn frame_texture(frame: &Frame, color_state: Option<&gdk::ColorState>) -> gdk::Texture {
    let (width, height) = (frame.width, frame.height);
    let (chroma_width, chroma_height) = (width.div_ceil(2), height.div_ceil(2));
    let mut builder = gdk::MemoryTextureBuilder::new()
        .set_bytes(Some(&frame.bytes))
        .set_format(gdk::MemoryFormat::G8B8R8420)
        .set_width(width as i32)
        .set_height(height as i32)
        .set_stride_for_plane(0, width)
        .set_offset(1, width * height)
        .set_stride_for_plane(1, chroma_width)
        .set_offset(2, width * height + chroma_width * chroma_height)
        .set_stride_for_plane(2, chroma_width);
    if let Some(color_state) = color_state {
        builder = builder.set_color_state(color_state);
    }
    builder.build()
}

/// The largest width and height of all monitors, in pixels.
fn largest_monitor_size() -> (u32, u32) {
    let monitors = gdk::Display::default().map(|display| display.monitors());
    monitors
        .iter()
        .flat_map(|monitors| monitors.iter::<gdk::Monitor>().flatten())
        .map(|monitor| {
            let (geometry, scale) = (monitor.geometry(), monitor.scale());
            let pixels = |length: i32| (length as f64 * scale).round() as u32;
            (pixels(geometry.width()), pixels(geometry.height()))
        })
        .reduce(|a, b| (a.0.max(b.0), a.1.max(b.1)))
        .filter(|(width, height)| *width > 0 && *height > 0)
        .unwrap_or((3840, 2160))
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct VideoPaintable {
        pub size: Cell<(i32, i32)>,
        pub texture: RefCell<Option<gdk::Texture>>,
        /// Notified whenever `texture` is drawn.
        pub drawn: Rc<Notify>,
        pub(crate) stream: RefCell<Option<VideoStream>>,
        pub play_task: RefCell<Option<glib::JoinHandle<()>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for VideoPaintable {
        const NAME: &'static str = "OkShellVideoPaintable";
        type Type = super::VideoPaintable;
        type Interfaces = (gdk::Paintable,);
    }

    impl ObjectImpl for VideoPaintable {
        fn dispose(&self) {
            self.stream.take();
            // Dropping the handle alone would leave the task running.
            if let Some(task) = self.play_task.take() {
                task.abort();
            }
            self.texture.take();
        }
    }

    impl PaintableImpl for VideoPaintable {
        fn flags(&self) -> gdk::PaintableFlags {
            gdk::PaintableFlags::STATIC_SIZE
        }

        fn intrinsic_width(&self) -> i32 {
            self.size.get().0
        }

        fn intrinsic_height(&self) -> i32 {
            self.size.get().1
        }

        fn current_image(&self) -> gdk::Paintable {
            match &*self.texture.borrow() {
                Some(texture) => texture.clone().upcast(),
                None => gdk::Paintable::new_empty(self.size.get().0, self.size.get().1),
            }
        }

        fn snapshot(&self, snapshot: &gdk::Snapshot, width: f64, height: f64) {
            if let Some(texture) = &*self.texture.borrow() {
                texture.snapshot(snapshot, width, height);
            }
            self.drawn.notify_one();
        }
    }
}
