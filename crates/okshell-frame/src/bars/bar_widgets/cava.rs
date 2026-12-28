use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use crate::bars::bar::{BarType, bar_style};
use crate::common_widgets::slide_toggle::SlideToggle;
use futures::StreamExt;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::schema::bars::{BarStyle, CavaConfig, CavaStyle};
use relm4::gtk::prelude::*;
use relm4::gtk::{cairo, gdk, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tracing::{error, warn};
use wayle_cava::{CavaService, InputMethod};

const BAR_SPACING: i32 = 1;
/// Cava values are normalized to 0.0..=1.0.
const MAX_VALUE: f64 = 1.0;
/// Frames whose loudest value is at or below this are fully hidden.
const SILENCE_THRESHOLD: f64 = 0.02;
/// Frames whose loudest value is at or above this are fully opaque; between
/// this and `SILENCE_THRESHOLD` the waveform fades out.
const FADE_OUT_LEVEL: f64 = 0.15;
/// Used when the stroke node reports no border width.
const DEFAULT_STROKE_WIDTH: f64 = 1.0;
/// How far from the center line the waveform fades in, as a fraction of the
/// full amplitude. At the center line it is fully transparent.
const CENTER_FADE: f64 = 0.35;

/// How long it has to be silent before the widget hides, so it stays put between
/// tracks.
const HIDE_DELAY: Duration = Duration::from_secs(3);

/// Settings not exposed in `CavaConfig`.
const FRAMERATE: u32 = 30;
const INPUT: InputMethod = InputMethod::PipeWire;
const SOURCE: &str = "auto";

/// Tracks whether there is sound, or there was within the last `HIDE_DELAY`.
#[derive(Debug, Default)]
struct Activity {
    active: bool,
    /// Identifies the running silence timeout, if any.
    timeout: Option<u64>,
    last_timeout: u64,
}

impl Activity {
    /// Returns the id of a timeout to start, when it just became silent.
    fn on_frame(&mut self, silent: bool) -> Option<u64> {
        if !silent {
            self.active = true;
            self.timeout = None;
            return None;
        }
        if !self.active || self.timeout.is_some() {
            return None;
        }
        self.last_timeout += 1;
        self.timeout = Some(self.last_timeout);
        self.timeout
    }

    /// Timeouts that sound has interrupted are ignored.
    fn on_timeout(&mut self, id: u64) {
        if self.timeout == Some(id) {
            self.timeout = None;
            self.active = false;
        }
    }
}

#[derive(Debug)]
pub(crate) struct CavaModel {
    bar_width: i32,
    orientation: gtk::Orientation,
    style: CavaStyle,
    flip_order: bool,
    mirror: bool,
    /// With mirror on, an odd count shares a single center bar.
    odd_count: bool,
    bars: Vec<CavaBar>,
    /// Latest arranged frame, read by the waveform's draw func.
    wave_values: Rc<RefCell<Vec<f64>>>,
    fill_waveform: bool,
    /// Whether the last frame had NaN or infinite values, so a run of bad
    /// frames is only logged once.
    bad_frame: bool,
    activity: Activity,
    /// Hide while silent. Only on bars with the Sections style, where the empty
    /// space would stand out.
    hide_when_silent: bool,
    toggle: SlideToggle,
    _effects: EffectScope,
}

#[derive(Debug, Clone)]
struct CavaBar {
    container: gtk::Box,
    start: gtk::LevelBar,
    end: gtk::LevelBar,
}

#[derive(Debug)]
pub(crate) enum CavaInput {
    SetHideWhenSilent(bool),
    SilenceTimeout(u64),
}

#[derive(Debug)]
pub(crate) enum CavaOutput {}

pub(crate) struct CavaInit {
    /// Orientation of the stack of bars. Horizontal lays the bars side by side
    /// and they grow vertically; vertical stacks them and they grow horizontally.
    pub(crate) orientation: gtk::Orientation,
    pub(crate) bar_type: BarType,
    pub(crate) config: CavaConfig,
}

#[derive(Debug)]
pub(crate) enum CavaCommandOutput {
    Values(Vec<f64>),
}

#[relm4::component(pub)]
impl Component for CavaModel {
    type CommandOutput = CavaCommandOutput;
    type Input = CavaInput;
    type Output = CavaOutput;
    type Init = CavaInit;

    view! {
        #[root]
        gtk::Revealer {
            set_hexpand: false,
            set_vexpand: false,

            gtk::Box {
                set_css_classes: &["cava-bar-widget", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,

                // The bar's `.ok-bar-widget > *` padding lands on this box,
                // not on each individual bar.
                #[name = "bars"]
                gtk::Box {
                    add_css_class: "cava-bars",
                    set_orientation: model.orientation,
                    set_spacing: BAR_SPACING,
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                },

                #[name = "wave"]
                gtk::DrawingArea {
                    add_css_class: "cava-waveform",
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                },

                // Never shown. Exists so `--border-width` can be read back as a real
                // computed border width; GTK has no API for custom properties.
                #[name = "wave_stroke"]
                gtk::Box {
                    add_css_class: "cava-waveform-stroke",
                    set_visible: false,
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let config = params.config;

        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        let bar_type = params.bar_type;
        effects.push(move |_| {
            let hide = bar_style(bar_type) == BarStyle::Sections;
            sender_clone.input(CavaInput::SetHideWhenSilent(hide));
        });

        let toggle = SlideToggle::new(&root, params.orientation);

        let model = CavaModel {
            bar_width: config.bar_width as i32,
            orientation: params.orientation,
            style: config.style,
            flip_order: config.flip_order,
            mirror: config.mirror,
            odd_count: config.bars % 2 == 1,
            bars: Vec::new(),
            wave_values: Rc::default(),
            fill_waveform: config.fill_waveform,
            bad_frame: false,
            activity: Activity::default(),
            hide_when_silent: true,
            toggle,
            _effects: effects,
        };

        let widgets = view_output!();

        // The waveform takes up the same length the bars would.
        let count = config.bars as i32;
        let wave_length = count * model.bar_width + (count - 1).max(0) * BAR_SPACING;

        // Fill the available space along the direction the bars move, and stay
        // centered along the direction they're stacked.
        match model.orientation {
            gtk::Orientation::Vertical => {
                widgets.bars.set_halign(gtk::Align::Fill);
                widgets.wave.set_halign(gtk::Align::Fill);
                widgets.wave.set_height_request(wave_length);
            }
            _ => {
                widgets.bars.set_valign(gtk::Align::Fill);
                widgets.wave.set_valign(gtk::Align::Fill);
                widgets.wave.set_width_request(wave_length);
            }
        }

        widgets.bars.set_visible(model.style == CavaStyle::Bars);
        widgets.wave.set_visible(model.style == CavaStyle::Waveform);

        let wave_values = model.wave_values.clone();
        let orientation = model.orientation;
        let fill = model.fill_waveform;
        let stroke_node = widgets.wave_stroke.clone();
        widgets.wave.set_draw_func(move |area, cr, width, height| {
            draw_waveform(
                cr,
                &area.color(),
                stroke_width(&stroke_node),
                fill,
                orientation,
                width as f64,
                height as f64,
                &wave_values.borrow(),
            );
        });

        // The service lives entirely inside this task. A config change rebuilds
        // the whole widget; dropping its controller shuts this task down, which
        // drops the service and stops cava. GTK widgets can't be touched from
        // here, so values go back to the main thread as command output.
        sender.command(move |out, shutdown| {
            shutdown
                .register(async move {
                    let service = match build_service(&config).await {
                        Ok(service) => service,
                        Err(err) => {
                            error!(error = %err, "cava service failed to start");
                            return;
                        }
                    };

                    let mut values = service.values.watch();
                    while let Some(frame) = values.next().await {
                        if out.send(CavaCommandOutput::Values(frame)).is_err() {
                            break;
                        }
                    }
                })
                .drop_on_shutdown()
        });

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            CavaInput::SetHideWhenSilent(hide) => self.hide_when_silent = hide,
            CavaInput::SilenceTimeout(id) => self.activity.on_timeout(id),
        }
        self.update_shown();
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            CavaCommandOutput::Values(mut values) => {
                let bad_frame = replace_non_finite(&mut values);
                if bad_frame && !self.bad_frame {
                    warn!("cava produced non-finite values, showing them as silence");
                }
                self.bad_frame = bad_frame;

                self.set_values(widgets, &values);

                let silent = values.iter().all(|v| *v <= SILENCE_THRESHOLD);
                if let Some(id) = self.activity.on_frame(silent) {
                    let input = sender.input_sender().clone();
                    glib::timeout_add_local_once(HIDE_DELAY, move || {
                        let _ = input.send(CavaInput::SilenceTimeout(id));
                    });
                }
                self.update_shown();
            }
        }
    }
}

async fn build_service(config: &CavaConfig) -> Result<CavaService, wayle_cava::Error> {
    CavaService::builder()
        .bars(cava_bar_count(config))
        .framerate(FRAMERATE)
        .autosens(config.autosens)
        .stereo(config.stereo)
        .noise_reduction(config.noise_reduction.0)
        .monstercat(config.monstercat.0)
        .waves(config.waves)
        .low_cutoff(config.low_cutoff)
        .high_cutoff(config.high_cutoff)
        .input(INPUT)
        .source(SOURCE)
        .build()
        .await
}

/// Turns NaN and infinite values into silence. `clamp` lets NaN through, and GTK
/// logs a critical for every level bar that is given one. Returns whether there
/// were any.
fn replace_non_finite(values: &mut [f64]) -> bool {
    let mut found = false;
    for value in values.iter_mut().filter(|v| !v.is_finite()) {
        *value = 0.0;
        found = true;
    }
    found
}

/// When mirrored, cava only needs to produce one half (center bar included).
fn cava_bar_count(config: &CavaConfig) -> u16 {
    if config.mirror {
        config.bars.div_ceil(2)
    } else {
        config.bars
    }
}

/// Reads the stroke width that CSS put on the hidden stroke node.
fn stroke_width(node: &gtk::Box) -> f64 {
    #[allow(deprecated)]
    let width = node.style_context().border().top();
    if width > 0 {
        width as f64
    } else {
        DEFAULT_STROKE_WIDTH
    }
}

/// Draws a closed shape around the center line: the upper edge sits `value`
/// above it, the lower edge `value` below it, and both ends taper to the line.
#[allow(clippy::too_many_arguments)]
fn draw_waveform(
    cr: &cairo::Context,
    color: &gdk::RGBA,
    stroke_width: f64,
    fill: bool,
    orientation: gtk::Orientation,
    width: f64,
    height: f64,
    values: &[f64],
) {
    if values.is_empty() {
        return;
    }
    // Fade the whole shape out as the loudest value drops toward silence,
    // instead of it popping out of existence at the threshold.
    let peak = values.iter().fold(0.0_f64, |m, v| m.max(*v));
    let visibility = fade_out(peak);
    if visibility <= 0.0 {
        return;
    }

    // Work in (along, across) and map to (x, y) at the end.
    let vertical = orientation == gtk::Orientation::Vertical;
    let (length, thickness) = if vertical {
        (height, width)
    } else {
        (width, height)
    };
    let center = thickness / 2.0;
    // Keep the stroke inside the widget at full amplitude.
    let amplitude = (center - stroke_width / 2.0).max(0.0);
    let n = values.len() as f64;

    // Each value sits in the middle of its slot, like a bar would; the ends
    // are pinned to the center line.
    let mut points = Vec::with_capacity(values.len() + 2);
    points.push((0.0, 0.0));
    points.extend(values.iter().enumerate().map(|(i, v)| {
        (
            (i as f64 + 0.5) * length / n,
            v.clamp(0.0, MAX_VALUE) * amplitude,
        )
    }));
    points.push((length, 0.0));

    let to_xy = |along: f64, across: f64| {
        if vertical {
            (across, along)
        } else {
            (along, across)
        }
    };
    let upper: Vec<(f64, f64)> = points.iter().map(|&(a, o)| to_xy(a, center - o)).collect();
    let lower: Vec<(f64, f64)> = points
        .iter()
        .rev()
        .map(|&(a, o)| to_xy(a, center + o))
        .collect();

    cr.new_path();
    cr.move_to(upper[0].0, upper[0].1);
    smooth_through(cr, &upper);
    // `lower` starts where `upper` ended, so the path continues seamlessly.
    smooth_through(cr, &lower);
    cr.close_path();

    let (r, g, b, a) = (
        color.red() as f64,
        color.green() as f64,
        color.blue() as f64,
        color.alpha() as f64 * visibility,
    );

    if fill || thickness <= 0.0 {
        cr.set_source_rgba(r, g, b, a);
    } else {
        // Outline only: fade to transparent on the center line so quiet
        // stretches (and the tapered ends) don't leave a flat line behind.
        let fade = (amplitude * CENTER_FADE).max(stroke_width);
        let gradient = if vertical {
            cairo::LinearGradient::new(0.0, 0.0, thickness, 0.0)
        } else {
            cairo::LinearGradient::new(0.0, 0.0, 0.0, thickness)
        };
        let offset = |px: f64| (px / thickness).clamp(0.0, 1.0);
        gradient.add_color_stop_rgba(0.0, r, g, b, a);
        gradient.add_color_stop_rgba(offset(center - fade), r, g, b, a);
        gradient.add_color_stop_rgba(offset(center), r, g, b, 0.0);
        gradient.add_color_stop_rgba(offset(center + fade), r, g, b, a);
        gradient.add_color_stop_rgba(1.0, r, g, b, a);
        if cr.set_source(&gradient).is_err() {
            cr.set_source_rgba(r, g, b, a);
        }
    }
    cr.set_line_width(stroke_width);
    cr.set_line_join(cairo::LineJoin::Round);
    if fill {
        let _ = cr.fill_preserve();
    }
    let _ = cr.stroke();
}

/// Opacity for a frame whose loudest value is `peak`: 0 at or below
/// `SILENCE_THRESHOLD`, easing up to 1 at `FADE_OUT_LEVEL`.
fn fade_out(peak: f64) -> f64 {
    let t = ((peak - SILENCE_THRESHOLD) / (FADE_OUT_LEVEL - SILENCE_THRESHOLD)).clamp(0.0, 1.0);
    // Smoothstep, so the fade has no hard corners at either end.
    t * t * (3.0 - 2.0 * t)
}

/// Continues the current path through `points` (starting from `points[0]`,
/// which must be the current point), using quadratic curves between midpoints.
fn smooth_through(cr: &cairo::Context, points: &[(f64, f64)]) {
    for i in 1..points.len().saturating_sub(1) {
        let (qx, qy) = points[i];
        let (nx, ny) = points[i + 1];
        let (ex, ey) = ((qx + nx) / 2.0, (qy + ny) / 2.0);
        let (sx, sy) = cr.current_point().unwrap_or((qx, qy));
        // Quadratic -> cubic.
        cr.curve_to(
            sx + 2.0 / 3.0 * (qx - sx),
            sy + 2.0 / 3.0 * (qy - sy),
            ex + 2.0 / 3.0 * (qx - ex),
            ey + 2.0 / 3.0 * (qy - ey),
            ex,
            ey,
        );
    }
    if let Some(&(x, y)) = points.last() {
        cr.line_to(x, y);
    }
}

impl CavaModel {
    fn update_shown(&self) {
        self.toggle
            .set_shown(!self.hide_when_silent || self.activity.active);
    }

    /// Bars move perpendicular to the direction they're stacked in.
    fn bar_orientation(&self) -> gtk::Orientation {
        match self.orientation {
            gtk::Orientation::Vertical => gtk::Orientation::Horizontal,
            _ => gtk::Orientation::Vertical,
        }
    }

    fn new_level_bar(&self, inverted: bool) -> gtk::LevelBar {
        let bar_orientation = self.bar_orientation();
        let vertical = bar_orientation == gtk::Orientation::Vertical;

        let bar = gtk::LevelBar::builder()
            .orientation(bar_orientation)
            .inverted(inverted)
            .min_value(0.0)
            .max_value(MAX_VALUE)
            .hexpand(!vertical)
            .vexpand(vertical)
            .build();

        // GTK's default offsets (low/high/full) would tag bars and style them
        // like a battery level. Drop them so the filled block is styled only by CSS.
        for name in ["low", "high", "full"] {
            bar.remove_offset_value(Some(name));
        }

        bar
    }

    /// Each value gets two level bars back to back in a homogeneous box, so each
    /// takes half the length. Both fill from the shared middle outward.
    fn new_bar(&self) -> CavaBar {
        let bar_orientation = self.bar_orientation();
        let vertical = bar_orientation == gtk::Orientation::Vertical;

        let container = gtk::Box::builder()
            .orientation(bar_orientation)
            .css_classes(["cava-bar"])
            .homogeneous(true)
            .spacing(0)
            .hexpand(!vertical)
            .vexpand(vertical)
            .build();

        // Top/left half: inverted, so it fills from its bottom/right end (the middle).
        let start = self.new_level_bar(true);
        // Bottom/right half: normal, so it fills from its top/left end (the middle).
        let end = self.new_level_bar(false);

        container.append(&start);
        container.append(&end);

        let bar = CavaBar {
            container,
            start,
            end,
        };
        self.apply_bar_width(&bar);
        bar
    }

    /// Thickness of a bar along the direction the bars are stacked.
    fn apply_bar_width(&self, bar: &CavaBar) {
        match self.orientation {
            gtk::Orientation::Vertical => bar.container.set_height_request(self.bar_width),
            _ => bar.container.set_width_request(self.bar_width),
        }
    }

    fn rebuild_bars(&mut self, container: &gtk::Box, count: usize) {
        for bar in self.bars.drain(..) {
            container.remove(&bar.container);
        }
        for _ in 0..count {
            let bar = self.new_bar();
            container.append(&bar.container);
            self.bars.push(bar);
        }
    }

    /// Turns a frame from cava into the values for each on-screen bar, in order.
    /// When mirrored, the frame is one half ordered outer -> center.
    fn arrange(&self, values: &[f64]) -> Vec<f64> {
        let mut out: Vec<f64> = if self.flip_order {
            values.iter().rev().copied().collect()
        } else {
            values.to_vec()
        };

        if self.mirror {
            // Odd counts share the center bar, so skip it on the way back out.
            let skip_center = usize::from(self.odd_count);
            let tail: Vec<f64> = out.iter().rev().skip(skip_center).copied().collect();
            out.extend(tail);
        }

        out
    }

    fn set_values(&mut self, widgets: &CavaModelWidgets, values: &[f64]) {
        let values = self.arrange(values);
        match self.style {
            CavaStyle::Bars => self.set_bar_values(&widgets.bars, &values),
            CavaStyle::Waveform => {
                *self.wave_values.borrow_mut() = values;
                widgets.wave.queue_draw();
            }
        }
    }

    fn set_bar_values(&mut self, container: &gtk::Box, values: &[f64]) {
        if self.bars.len() != values.len() {
            self.rebuild_bars(container, values.len());
        }
        for (bar, value) in self.bars.iter().zip(values) {
            let value = value.clamp(0.0, MAX_VALUE);
            bar.start.set_value(value);
            bar.end.set_value(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_only_after_uninterrupted_silence() {
        let mut activity = Activity::default();
        // Nothing to hide before the first sound.
        assert_eq!(activity.on_frame(true), None);

        activity.on_frame(false);
        assert!(activity.active);
        let first = activity.on_frame(true).unwrap();
        // One timeout for the whole silence, not one per frame.
        assert_eq!(activity.on_frame(true), None);

        // Sound came back, so the first timeout doesn't count anymore.
        activity.on_frame(false);
        let second = activity.on_frame(true).unwrap();
        activity.on_timeout(first);
        assert!(activity.active);
        activity.on_timeout(second);
        assert!(!activity.active);
    }

    #[test]
    fn non_finite_values_become_silence() {
        let mut values = [0.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.2];
        assert!(replace_non_finite(&mut values));
        assert_eq!(values, [0.5, 0.0, 0.0, 0.0, 1.2]);
    }

    #[test]
    fn finite_values_are_untouched() {
        let mut values = [0.0, 0.5, 1.2];
        assert!(!replace_non_finite(&mut values));
        assert_eq!(values, [0.0, 0.5, 1.2]);
    }
}
