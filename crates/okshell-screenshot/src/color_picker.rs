//! Pick a color from the screen. Every output is captured first and shown frozen
//! in a fullscreen overlay, with a magnifier that follows the pointer.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use crate::capture::CaptureBackend;
use crate::common::*;
use crate::utils::{find_gdk_monitor, query_outputs};
use gtk4::prelude::*;
use gtk4::{cairo, gdk, gio, glib};
use gtk4_layer_shell::LayerShell;

/// Pixels shown across the magnifier. Odd, so one is in the center.
const LENS_CELLS: i32 = 15;
/// Size each magnified pixel is drawn at.
const CELL_SIZE: f64 = 11.0;
const LENS_RADIUS: f64 = LENS_CELLS as f64 * CELL_SIZE / 2.0;
const LABEL_HEIGHT: f64 = 28.0;
const LABEL_GAP: f64 = 10.0;

/// A captured output. Pixels are tightly packed RGBA.
struct Frame {
    pixels: glib::Bytes,
    width: i32,
    height: i32,
}

impl Frame {
    fn new(mut image: image::RgbaImage) -> Self {
        // Screens are opaque, but some compositors leave junk in the alpha channel.
        for pixel in image.pixels_mut() {
            pixel.0[3] = 255;
        }
        Self {
            width: image.width() as i32,
            height: image.height() as i32,
            pixels: glib::Bytes::from_owned(image.into_raw()),
        }
    }

    fn color_at(&self, x: i32, y: i32) -> Option<[u8; 3]> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        let offset = (y as usize * self.width as usize + x as usize) * 4;
        self.pixels.get(offset..offset + 3)?.try_into().ok()
    }

    /// The pixel under a point in a widget that shows the whole frame.
    fn pixel_at(&self, point: (f64, f64), widget_size: (i32, i32)) -> (i32, i32) {
        let scale = |pos: f64, widget: i32, frame: i32| {
            let pixel = pos * f64::from(frame) / f64::from(widget.max(1));
            (pixel.floor() as i32).clamp(0, (frame - 1).max(0))
        };
        (
            scale(point.0, widget_size.0, self.width),
            scale(point.1, widget_size.1, self.height),
        )
    }

    fn texture(&self) -> gdk::MemoryTexture {
        gdk::MemoryTexture::new(
            self.width,
            self.height,
            gdk::MemoryFormat::R8g8b8a8,
            &self.pixels,
            self.width as usize * 4,
        )
    }
}

fn to_hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

type OnDone = Box<dyn FnOnce(Result<String>)>;

struct PickerState {
    on_done: RefCell<Option<OnDone>>,
    windows: RefCell<Vec<gtk4::Window>>,
}

impl PickerState {
    fn finish(&self, result: Result<String>) {
        // Taken first: closing the windows can call this again.
        let Some(on_done) = self.on_done.take() else {
            return;
        };
        for window in self.windows.take() {
            window.close();
        }
        PICKING.set(false);
        on_done(result);
    }
}

thread_local! {
    /// Set while a picker is open, so a second one can't capture the first.
    static PICKING: Cell<bool> = const { Cell::new(false) };
}

/// Let the user pick a color from any output, after `delay`. Must be called on the
/// GTK thread, where `on_done` is also called with the color as `#RRGGBB`, or
/// `ScreenshotError::Cancelled`. Does nothing if a picker is already open.
pub fn pick_color<F>(delay: Duration, on_done: F)
where
    F: FnOnce(Result<String>) + 'static,
{
    if PICKING.replace(true) {
        return;
    }

    glib::spawn_future_local(async move {
        if !delay.is_zero() {
            glib::timeout_future(delay).await;
        }

        let state = Rc::new(PickerState {
            on_done: RefCell::new(Some(Box::new(on_done))),
            windows: RefCell::new(Vec::new()),
        });

        let captured = match query_outputs() {
            Ok(outputs) => gio::spawn_blocking(move || capture_frames(outputs))
                .await
                .unwrap_or_else(|_| Err(ScreenshotError::CaptureFailed("capture panicked".into()))),
            Err(e) => Err(e),
        };

        match captured {
            Ok(frames) => open_overlays(frames, &state),
            Err(e) => state.finish(Err(e)),
        }
    });
}

fn capture_frames(outputs: Vec<OutputInfo>) -> Result<Vec<(OutputInfo, Frame)>> {
    let backend = CaptureBackend::new()?;
    outputs
        .into_iter()
        .map(|output| {
            let image = backend.capture_output_upright(&output.name)?;
            Ok((output, Frame::new(image)))
        })
        .collect()
}

fn open_overlays(frames: Vec<(OutputInfo, Frame)>, state: &Rc<PickerState>) {
    let monitors = gdk::Display::default().expect("no display").monitors();
    let windows: Vec<_> = frames
        .into_iter()
        .filter_map(|(output, frame)| {
            let monitor = find_gdk_monitor(&monitors, &output)?;
            Some(create_overlay(&monitor, frame, state))
        })
        .collect();

    if windows.is_empty() {
        state.finish(Err(ScreenshotError::CaptureFailed(
            "no outputs found".into(),
        )));
        return;
    }

    state.windows.replace(windows.clone());
    for window in windows {
        window.present();
    }
}

fn create_overlay(monitor: &gdk::Monitor, frame: Frame, state: &Rc<PickerState>) -> gtk4::Window {
    let window = gtk4::Window::new();
    window.set_decorated(false);
    window.init_layer_shell();
    window.set_layer(gtk4_layer_shell::Layer::Overlay);
    for edge in [
        gtk4_layer_shell::Edge::Top,
        gtk4_layer_shell::Edge::Bottom,
        gtk4_layer_shell::Edge::Left,
        gtk4_layer_shell::Edge::Right,
    ] {
        window.set_anchor(edge, true);
    }
    window.set_exclusive_zone(-1);
    window.set_keyboard_mode(gtk4_layer_shell::KeyboardMode::OnDemand);
    window.set_namespace(Some("okshell-color-picker"));
    window.set_monitor(Some(monitor));
    window.add_css_class("screenshot-overlay");
    window.set_cursor_from_name(Some("none"));

    let picture = gtk4::Picture::for_paintable(&frame.texture());
    picture.set_content_fit(gtk4::ContentFit::Fill);

    let lens = gtk4::DrawingArea::new();
    lens.add_css_class("screenshot-area-selector");

    let overlay = gtk4::Overlay::new();
    overlay.set_child(Some(&picture));
    overlay.add_overlay(&lens);
    window.set_child(Some(&overlay));

    let frame = Rc::new(frame);
    let pointer: Rc<Cell<Option<(f64, f64)>>> = Rc::default();

    let frame_draw = Rc::clone(&frame);
    let pointer_draw = Rc::clone(&pointer);
    lens.set_draw_func(move |lens, cr, width, height| {
        if let Some(point) = pointer_draw.get() {
            draw_lens(cr, (width, height), point, &frame_draw, &lens.color()).ok();
        }
    });

    let motion = gtk4::EventControllerMotion::new();
    let move_to = {
        let pointer = Rc::clone(&pointer);
        let lens = lens.downgrade();
        move |point| {
            pointer.set(point);
            if let Some(lens) = lens.upgrade() {
                lens.queue_draw();
            }
        }
    };
    let on_enter = move_to.clone();
    let on_leave = move_to.clone();
    motion.connect_enter(move |_, x, y| on_enter(Some((x, y))));
    motion.connect_motion(move |_, x, y| move_to(Some((x, y))));
    motion.connect_leave(move |_| on_leave(None));
    lens.add_controller(motion);

    // Left click picks; any other button cancels.
    let click = gtk4::GestureClick::new();
    click.set_button(0);
    let state_click = Rc::clone(state);
    click.connect_released(move |gesture, _, x, y| {
        if gesture.current_button() != gdk::BUTTON_PRIMARY {
            state_click.finish(Err(ScreenshotError::Cancelled));
            return;
        }
        let Some(widget) = gesture.widget() else {
            return;
        };
        let (px, py) = frame.pixel_at((x, y), (widget.width(), widget.height()));
        if let Some(color) = frame.color_at(px, py) {
            state_click.finish(Ok(to_hex(color)));
        }
    });
    lens.add_controller(click);

    let keys = gtk4::EventControllerKey::new();
    let state_key = Rc::clone(state);
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            state_key.finish(Err(ScreenshotError::Cancelled));
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(keys);

    // The compositor can close an overlay, e.g. when its output is unplugged.
    let state_destroy = Rc::clone(state);
    window.connect_destroy(move |_| state_destroy.finish(Err(ScreenshotError::Cancelled)));

    window
}

/// Draw the magnified pixels around `point`, with the picked color's hex code below.
fn draw_lens(
    cr: &cairo::Context,
    size: (i32, i32),
    point: (f64, f64),
    frame: &Frame,
    outline: &gdk::RGBA,
) -> std::result::Result<(), cairo::Error> {
    use std::f64::consts::{PI, TAU};

    let (x, y) = point;
    let (px, py) = frame.pixel_at(point, size);
    let picked = frame.color_at(px, py).unwrap_or_default();
    let set_color = |[r, g, b]: [u8; 3]| {
        cr.set_source_rgb(
            f64::from(r) / 255.0,
            f64::from(g) / 255.0,
            f64::from(b) / 255.0,
        );
    };
    let set_outline = || {
        cr.set_source_rgba(
            outline.red().into(),
            outline.green().into(),
            outline.blue().into(),
            outline.alpha().into(),
        );
    };

    cr.save()?;
    cr.arc(x, y, LENS_RADIUS, 0.0, TAU);
    cr.clip();
    cr.set_antialias(cairo::Antialias::None);
    for row in 0..LENS_CELLS {
        for col in 0..LENS_CELLS {
            let half = LENS_CELLS / 2;
            // Past the edge of the screen is black.
            set_color(
                frame
                    .color_at(px + col - half, py + row - half)
                    .unwrap_or_default(),
            );
            cr.rectangle(
                x - LENS_RADIUS + f64::from(col) * CELL_SIZE,
                y - LENS_RADIUS + f64::from(row) * CELL_SIZE,
                CELL_SIZE,
                CELL_SIZE,
            );
            cr.fill()?;
        }
    }
    cr.restore()?;

    // The picked pixel, outlined in whichever of black or white stands out.
    set_color(contrasting(picked));
    cr.set_line_width(2.0);
    cr.rectangle(
        x - CELL_SIZE / 2.0,
        y - CELL_SIZE / 2.0,
        CELL_SIZE,
        CELL_SIZE,
    );
    cr.stroke()?;

    set_outline();
    cr.set_line_width(3.0);
    cr.arc(x, y, LENS_RADIUS, 0.0, TAU);
    cr.stroke()?;

    // Hex code on the picked color, above the lens if there's no room below.
    let hex = to_hex(picked);
    cr.select_font_face(
        "monospace",
        cairo::FontSlant::Normal,
        cairo::FontWeight::Bold,
    );
    cr.set_font_size(15.0);
    let text = cr.text_extents(&hex)?;
    let label_width = text.width() + 24.0;
    let below = y + LENS_RADIUS + LABEL_GAP;
    let top = if below + LABEL_HEIGHT > f64::from(size.1) {
        y - LENS_RADIUS - LABEL_GAP - LABEL_HEIGHT
    } else {
        below
    };
    let left = (x - label_width / 2.0).clamp(0.0, (f64::from(size.0) - label_width).max(0.0));

    let radius = LABEL_HEIGHT / 2.0;
    cr.new_sub_path();
    cr.arc(
        left + label_width - radius,
        top + radius,
        radius,
        -PI / 2.0,
        PI / 2.0,
    );
    cr.arc(left + radius, top + radius, radius, PI / 2.0, PI * 1.5);
    cr.close_path();
    set_color(picked);
    cr.fill_preserve()?;
    set_outline();
    cr.set_line_width(2.0);
    cr.stroke()?;

    set_color(contrasting(picked));
    cr.move_to(
        left + (label_width - text.width()) / 2.0 - text.x_bearing(),
        top + (LABEL_HEIGHT - text.height()) / 2.0 - text.y_bearing(),
    );
    cr.show_text(&hex)
}

/// Black or white, whichever is easier to see on `color`.
fn contrasting([r, g, b]: [u8; 3]) -> [u8; 3] {
    let brightness = (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
    if brightness > 127 { [0; 3] } else { [255; 3] }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4x2 pixels, where red is the x position and green is the y position.
    fn frame() -> Frame {
        Frame::new(image::RgbaImage::from_fn(4, 2, |x, y| {
            image::Rgba([x as u8, y as u8, 0xAB, 0])
        }))
    }

    #[test]
    fn reads_the_color_of_a_pixel() {
        assert_eq!(to_hex(frame().color_at(3, 1).unwrap()), "#0301AB");
    }

    #[test]
    fn has_no_color_outside_the_frame() {
        let frame = frame();
        for (x, y) in [(-1, 0), (0, -1), (4, 0), (0, 2)] {
            assert_eq!(frame.color_at(x, y), None);
        }
    }

    #[test]
    fn maps_points_to_pixels_on_scaled_outputs() {
        // Shown at 2x scale, so the widget is half the frame's size.
        let frame = frame();
        assert_eq!(frame.pixel_at((0.0, 0.0), (2, 1)), (0, 0));
        assert_eq!(frame.pixel_at((0.5, 0.5), (2, 1)), (1, 1));
        assert_eq!(frame.pixel_at((1.9, 0.9), (2, 1)), (3, 1));
        // The far edge still counts as the last pixel.
        assert_eq!(frame.pixel_at((2.0, 1.0), (2, 1)), (3, 1));
    }
}
