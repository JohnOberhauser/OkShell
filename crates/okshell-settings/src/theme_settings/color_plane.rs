//! Picks a color by dragging: a saturation/brightness plane with a hue bar below.
//! GTK's own color dialog is a separate window, which is awkward inside a page.

use relm4::gtk::cairo::{Context, LinearGradient};
use relm4::gtk::gdk;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::cell::Cell;
use std::f64::consts::TAU;
use std::rc::Rc;

/// Each component is from 0 to 1.
#[derive(Debug, Clone, Copy)]
struct Hsv {
    hue: f32,
    saturation: f32,
    value: f32,
}

impl Hsv {
    fn from_hex(hex: &str) -> Option<Self> {
        let rgb = gdk::RGBA::parse(hex).ok()?;
        let (hue, saturation, value) = gtk::rgb_to_hsv(rgb.red(), rgb.green(), rgb.blue());
        Some(Self {
            hue,
            saturation,
            value,
        })
    }

    fn rgb(self) -> (f64, f64, f64) {
        let (r, g, b) = gtk::hsv_to_rgb(self.hue, self.saturation, self.value);
        (r.into(), g.into(), b.into())
    }

    fn hex(self) -> String {
        let (r, g, b) = self.rgb();
        let byte = |channel: f64| (channel * 255.0).round() as u8;
        format!("#{:02X}{:02X}{:02X}", byte(r), byte(g), byte(b))
    }
}

#[derive(Debug)]
pub(super) struct ColorPlaneModel {
    /// Shared with the draw functions.
    color: Rc<Cell<Hsv>>,
}

#[derive(Debug)]
pub(super) enum ColorPlaneInput {
    SetHex(String),
    /// Where the pointer is on the plane, each from 0 to 1.
    PlaneDragged(f32, f32),
    HueDragged(f32),
    DragEnded,
}

#[derive(Debug)]
pub(super) enum ColorPlaneOutput {
    /// The color under the pointer while dragging.
    Preview(String),
    /// The drag ended on this color.
    Picked(String),
}

#[relm4::component(pub(super))]
impl Component for ColorPlaneModel {
    type CommandOutput = ();
    type Input = ColorPlaneInput;
    type Output = ColorPlaneOutput;
    type Init = String;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 12,

            #[name = "plane"]
            gtk::DrawingArea {
                add_css_class: "settings-color-swatch",
                set_height_request: 200,
                set_hexpand: true,
                set_overflow: gtk::Overflow::Hidden,
                set_cursor_from_name: Some("crosshair"),
            },

            #[name = "hue_bar"]
            gtk::DrawingArea {
                add_css_class: "settings-color-swatch",
                set_height_request: 24,
                set_hexpand: true,
                set_overflow: gtk::Overflow::Hidden,
                set_cursor_from_name: Some("crosshair"),
            },
        }
    }

    fn init(
        hex: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let color = Rc::new(Cell::new(Hsv::from_hex(&hex).unwrap_or(Hsv {
            hue: 0.0,
            saturation: 0.0,
            value: 0.0,
        })));
        let model = ColorPlaneModel {
            color: color.clone(),
        };
        let widgets = view_output!();

        let plane_color = color.clone();
        widgets.plane.set_draw_func(move |_, cr, width, height| {
            draw_plane(cr, width.into(), height.into(), plane_color.get());
        });
        widgets.hue_bar.set_draw_func(move |_, cr, width, height| {
            draw_hue_bar(cr, width.into(), height.into(), color.get());
        });

        connect_drag(&widgets.plane, &sender, |x, y| {
            ColorPlaneInput::PlaneDragged(x, y)
        });
        connect_drag(&widgets.hue_bar, &sender, |x, _| {
            ColorPlaneInput::HueDragged(x)
        });

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        let mut color = self.color.get();
        match message {
            ColorPlaneInput::SetHex(hex) => {
                // Grays have no hue, so don't lose the chosen one when our own
                // color comes back.
                if hex == color.hex() {
                    return;
                }
                let Some(new) = Hsv::from_hex(&hex) else {
                    return;
                };
                color = new;
            }
            ColorPlaneInput::PlaneDragged(x, y) => {
                color.saturation = x;
                color.value = 1.0 - y;
                let _ = sender.output(ColorPlaneOutput::Preview(color.hex()));
            }
            ColorPlaneInput::HueDragged(x) => {
                color.hue = x;
                let _ = sender.output(ColorPlaneOutput::Preview(color.hex()));
            }
            ColorPlaneInput::DragEnded => {
                let _ = sender.output(ColorPlaneOutput::Picked(color.hex()));
            }
        }
        self.color.set(color);
        widgets.plane.queue_draw();
        widgets.hue_bar.queue_draw();
    }
}

/// Reports presses and drags on `area` as positions from 0 to 1.
fn connect_drag(
    area: &gtk::DrawingArea,
    sender: &ComponentSender<ColorPlaneModel>,
    message: fn(f32, f32) -> ColorPlaneInput,
) {
    let send = {
        let sender = sender.clone();
        move |gesture: &gtk::GestureDrag, offset_x: f64, offset_y: f64| {
            let (Some((x, y)), Some(area)) = (gesture.start_point(), gesture.widget()) else {
                return;
            };
            let position = |at: f64, size: i32| (at / f64::from(size.max(1))).clamp(0.0, 1.0);
            sender.input(message(
                position(x + offset_x, area.width()) as f32,
                position(y + offset_y, area.height()) as f32,
            ));
        }
    };

    let drag = gtk::GestureDrag::new();
    let send_clone = send.clone();
    drag.connect_drag_begin(move |gesture, _, _| {
        gesture.set_state(gtk::EventSequenceState::Claimed);
        send_clone(gesture, 0.0, 0.0);
    });
    drag.connect_drag_update(send);
    let sender = sender.clone();
    drag.connect_drag_end(move |_, _, _| sender.input(ColorPlaneInput::DragEnded));
    area.add_controller(drag);
}

fn draw_plane(cr: &Context, width: f64, height: f64, color: Hsv) {
    let (r, g, b) = Hsv {
        saturation: 1.0,
        value: 1.0,
        ..color
    }
    .rgb();

    let saturation = LinearGradient::new(0.0, 0.0, width, 0.0);
    saturation.add_color_stop_rgb(0.0, 1.0, 1.0, 1.0);
    saturation.add_color_stop_rgb(1.0, r, g, b);
    let _ = cr.set_source(&saturation);
    let _ = cr.paint();

    let value = LinearGradient::new(0.0, 0.0, 0.0, height);
    value.add_color_stop_rgba(0.0, 0.0, 0.0, 0.0, 0.0);
    value.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 1.0);
    let _ = cr.set_source(&value);
    let _ = cr.paint();

    let x = f64::from(color.saturation) * width;
    let y = (1.0 - f64::from(color.value)) * height;
    draw_marker(cr, |cr| cr.arc(x, y, 7.0, 0.0, TAU));
}

fn draw_hue_bar(cr: &Context, width: f64, height: f64, color: Hsv) {
    let hues = LinearGradient::new(0.0, 0.0, width, 0.0);
    for step in 0..=6_u8 {
        let hue = f32::from(step) / 6.0;
        let (r, g, b) = Hsv {
            hue,
            saturation: 1.0,
            value: 1.0,
        }
        .rgb();
        hues.add_color_stop_rgb(hue.into(), r, g, b);
    }
    let _ = cr.set_source(&hues);
    let _ = cr.paint();

    let x = (f64::from(color.hue) * width).clamp(4.0, (width - 4.0).max(4.0));
    draw_marker(cr, |cr| cr.rectangle(x - 3.0, 2.0, 6.0, height - 4.0));
}

/// A white outline with a dark edge, visible on any color.
fn draw_marker(cr: &Context, path: impl Fn(&Context)) {
    for (line_width, gray) in [(4.0, 0.0), (2.0, 1.0)] {
        cr.new_path();
        path(cr);
        cr.set_line_width(line_width);
        cr.set_source_rgb(gray, gray, gray);
        let _ = cr.stroke();
    }
}
