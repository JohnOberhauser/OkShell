//! Usage over the last few minutes, drawn as filled lines.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use okshell_i18n::t;
use okshell_services::sys_info_service;
use okshell_utils::network_usage::format_rate;
use relm4::gtk::prelude::*;
use relm4::gtk::{self, cairo, glib};
use wayle_sysinfo::HISTORY_WINDOW;

use crate::menus::menu_widgets::weather::graph_common::{
    AXIS_LABEL_PAD, GraphTheme, hline, set_color, set_themed_draw_func, show_layout, text_layout,
    vline,
};

/// Room for half a label above and below the plot.
const LABEL_SPACE: i32 = 14;
/// The labels would overlap in a lower plot.
const MIN_HEIGHT: u32 = 30;
const MAX_HEIGHT: u32 = 1000;
/// Vertical lines split the graph into this many parts, one per minute.
const X_DIVISIONS: u64 = HISTORY_WINDOW.as_secs() / 60;
/// Extra space between a widget's bars and its graph.
const BARS_GAP: i32 = 10;
const LINE_WIDTH: f64 = 1.5;
const FILL_ALPHA: f64 = 0.2;
/// Readings further apart than this have a pause in polling between them, which
/// is drawn as 0. Must be longer than the slowest polling interval.
const MAX_GAP: Duration = Duration::from_secs(15);
/// The network graph's scale never gets smaller than this (bytes per second),
/// so background chatter doesn't look like heavy traffic.
const MIN_NETWORK_SCALE: f64 = 100_000.0;

#[derive(Debug, Clone, Copy)]
pub(crate) enum LineColor {
    Primary,
    Secondary,
    Tertiary,
}

struct Line {
    color: LineColor,
    samples: Vec<(Instant, f64)>,
}

struct GraphData {
    now: Instant,
    /// The value at the top of the graph.
    max: f64,
    /// The y-axis labels for the maximum, half of it, and 0.
    labels: [String; 3],
    /// The axis is at least as wide as this text, so the plot doesn't change its
    /// width along with the labels.
    widest_label: &'static str,
    lines: Vec<Line>,
}

/// The graph's top margin, which is only needed below bars.
pub(crate) fn top_margin(show_bars: bool) -> i32 {
    if show_bars { BARS_GAP } else { 0 }
}

/// A graph from 0 to 100%.
pub(crate) fn percent_graph(
    color: LineColor,
    height: u32,
    read: impl Fn() -> Vec<(Instant, f32)> + 'static,
) -> gtk::DrawingArea {
    history_graph(height, move || GraphData {
        now: Instant::now(),
        max: 100.0,
        labels: ["100%", "50%", "0%"].map(String::from),
        widest_label: "100%",
        lines: vec![Line {
            color,
            samples: read()
                .into_iter()
                .map(|(time, percent)| (time, percent as f64))
                .collect(),
        }],
    })
}

/// Download and upload, scaled to fit the highest rate in the graph. The caption
/// below shows each one's peak, which also tells which color is which.
pub(crate) fn network_graph(height: u32) -> gtk::Box {
    let peaks = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    peaks.set_halign(gtk::Align::End);
    let label = |text: &str, class: &str| {
        let label = gtk::Label::new(Some(text));
        label.add_css_class(class);
        peaks.append(&label);
        label
    };
    label(&t!("sysinfo-graph-peak"), "label-small-variant");
    label("↓", "usage-graph-download");
    let download_peak = label("", "label-small-variant");
    label("↑", "usage-graph-upload");
    let upload_peak = label("", "label-small-variant");

    let graph = history_graph(height, move || {
        let (mut download, mut upload) = (Vec::new(), Vec::new());
        for (time, rates) in sys_info_service()
            .network_history
            .filter_map(|rates| Some(*rates))
        {
            download.push((time, rates.rx_bytes_per_sec as f64));
            upload.push((time, rates.tx_bytes_per_sec as f64));
        }

        let peak = |samples: &[(Instant, f64)]| samples.iter().map(|s| s.1).fold(0.0, f64::max);
        let (download_max, upload_max) = (peak(&download), peak(&upload));
        download_peak.set_label(&format_rate(download_max as u64));
        upload_peak.set_label(&format_rate(upload_max as u64));

        let max = round_up(download_max.max(upload_max).max(MIN_NETWORK_SCALE));
        GraphData {
            now: Instant::now(),
            max,
            labels: [max, max / 2.0, 0.0].map(axis_rate),
            widest_label: "500 MB/s",
            lines: vec![
                Line {
                    color: LineColor::Primary,
                    samples: download,
                },
                Line {
                    color: LineColor::Tertiary,
                    samples: upload,
                },
            ],
        }
    });

    let root = gtk::Box::new(gtk::Orientation::Vertical, 4);
    root.append(&graph);
    root.append(&peaks);
    root
}

/// Rounds up to 1, 2, or 5 times a power of ten, for readable axis labels.
fn round_up(value: f64) -> f64 {
    let power = 10f64.powf(value.log10().floor());
    [1.0, 2.0, 5.0]
        .into_iter()
        .map(|step| step * power)
        .find(|rounded| *rounded >= value)
        .unwrap_or(10.0 * power)
}

/// For example "5 MB/s", where `format_rate` has "5.0 MB/s".
fn axis_rate(rate: f64) -> String {
    format_rate(rate.round() as u64).replace(".0 ", " ")
}

/// A graph that calls `read` every second while it's on screen, so it keeps moving
/// also when the values don't change.
fn history_graph(height: u32, read: impl Fn() -> GraphData + 'static) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::new();
    area.add_css_class("usage-graph");
    area.set_hexpand(true);
    area.set_content_height(height.clamp(MIN_HEIGHT, MAX_HEIGHT) as i32 + LABEL_SPACE);

    let data = Rc::new(RefCell::new(GraphData {
        now: Instant::now(),
        max: 1.0,
        labels: Default::default(),
        widest_label: "",
        lines: Vec::new(),
    }));
    set_themed_draw_func(&area, data.clone(), draw);

    let refresh = Rc::new(move |area: &gtk::DrawingArea| {
        *data.borrow_mut() = read();
        area.queue_draw();
    });
    let timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::default();
    let running = timer.clone();
    area.connect_map(move |area| {
        refresh(area);
        let refresh = refresh.clone();
        let weak = area.downgrade();
        let id = glib::timeout_add_seconds_local(1, move || {
            if let Some(area) = weak.upgrade() {
                refresh(&area);
            }
            glib::ControlFlow::Continue
        });
        if let Some(old) = running.replace(Some(id)) {
            old.remove();
        }
    });
    // GTK also unmaps a widget before destroying it, so this always runs.
    area.connect_unmap(move |_| {
        if let Some(id) = timer.take() {
            id.remove();
        }
    });

    area
}

fn draw(
    area: &gtk::DrawingArea,
    cr: &cairo::Context,
    w: f64,
    h: f64,
    data: &GraphData,
    theme: &GraphTheme,
) {
    let (_, min_width, label_height) = text_layout(area, data.widest_label);
    let labels = data.labels.each_ref().map(|text| text_layout(area, text));
    let axis_width = labels.iter().map(|l| l.1).fold(min_width, f64::max);

    // Whole pixels, so the grid lines stay crisp.
    let left = (axis_width + AXIS_LABEL_PAD).ceil();
    let top = (label_height / 2.0).ceil();
    // The last grid lines still have to fit in.
    let (w, bottom) = (w - left - 1.0, h - top - 1.0);
    let height = bottom - top;
    if w <= 0.0 || height <= 0.0 {
        return;
    }

    set_color(cr, theme.label, 1.0);
    for (i, (layout, text_width, text_height)) in labels.iter().enumerate() {
        let y = top + height * i as f64 / 2.0;
        show_layout(cr, layout, axis_width - text_width, y - text_height / 2.0);
    }

    // From here on, x is relative to the plot.
    cr.translate(left, 0.0);

    cr.set_line_width(1.0);
    set_color(cr, theme.grid, 1.0);
    for i in 0..=2 {
        hline(cr, top + height * i as f64 / 2.0, w + 1.0);
    }
    for i in 0..=X_DIVISIONS {
        vline(cr, w * i as f64 / X_DIVISIONS as f64, top, bottom);
    }
    let _ = cr.stroke();

    // The oldest reading is from just before the window.
    cr.rectangle(0.0, 0.0, w + 1.0, h);
    cr.clip();

    for line in &data.lines {
        let color = match line.color {
            LineColor::Primary => theme.primary,
            LineColor::Secondary => theme.secondary,
            LineColor::Tertiary => theme.tertiary,
        };
        let points: Vec<(f64, f64)> = outline(&line.samples, data.now)
            .into_iter()
            .map(|(age, value)| {
                let x = w * (1.0 - age / HISTORY_WINDOW.as_secs_f64());
                let y = bottom - (value / data.max).clamp(0.0, 1.0) * height;
                (x, y)
            })
            .collect();

        cr.new_path();
        for &(x, y) in &points {
            cr.line_to(x, y);
        }
        set_color(cr, color, 1.0);
        cr.set_line_width(LINE_WIDTH);
        cr.set_line_join(cairo::LineJoin::Round);
        let _ = cr.stroke_preserve();

        // The points always span the whole width.
        cr.line_to(w, bottom);
        cr.line_to(points[0].0, bottom);
        cr.close_path();
        set_color(cr, color, FILL_ALPHA);
        let _ = cr.fill();
    }
}

/// The points of the line from the start of the window until now, as ages in
/// seconds and values. It's 0 wherever nothing was recorded, and the newest value
/// is held until now.
fn outline(samples: &[(Instant, f64)], now: Instant) -> Vec<(f64, f64)> {
    let max_gap = MAX_GAP.as_secs_f64();
    let mut points = Vec::with_capacity(samples.len() + 3);
    let mut previous = None;
    for &(time, value) in samples {
        let age = now.saturating_duration_since(time).as_secs_f64();
        match previous {
            Some(previous) if previous - age > max_gap => {
                points.extend([(previous, 0.0), (age, 0.0)]);
            }
            None if age < HISTORY_WINDOW.as_secs_f64() => {
                points.extend([(HISTORY_WINDOW.as_secs_f64(), 0.0), (age, 0.0)]);
            }
            _ => {}
        }
        points.push((age, value));
        previous = Some(age);
    }

    match points.last() {
        Some(&(age, value)) if age <= max_gap => points.push((0.0, value)),
        Some(&(age, _)) => points.extend([(age, 0.0), (0.0, 0.0)]),
        None => points.extend([(HISTORY_WINDOW.as_secs_f64(), 0.0), (0.0, 0.0)]),
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline_at(now: u64, samples: &[(u64, f64)]) -> Vec<(f64, f64)> {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let samples: Vec<_> = samples.iter().map(|&(t, v)| (at(t), v)).collect();
        outline(&samples, at(now))
    }

    #[test]
    fn network_axis_has_readable_labels() {
        let labels = |max| [max, max / 2.0].map(axis_rate);
        assert_eq!(labels(round_up(100_000.0)), ["100 KB/s", "50 KB/s"]);
        assert_eq!(labels(round_up(640_000.0)), ["1 MB/s", "500 KB/s"]);
        assert_eq!(labels(round_up(4_370_000.0)), ["5 MB/s", "2.5 MB/s"]);
        assert_eq!(labels(round_up(11_000_000.0)), ["20 MB/s", "10 MB/s"]);
        assert_eq!(axis_rate(0.0), "0 B/s");
    }

    #[test]
    fn unrecorded_time_is_zero() {
        let points = outline_at(63, &[(0, 1.0), (2, 2.0), (60, 3.0), (62, 4.0)]);
        let expected = [
            // Before the first reading.
            (300.0, 0.0),
            (63.0, 0.0),
            (63.0, 1.0),
            (61.0, 2.0),
            // The pause.
            (61.0, 0.0),
            (3.0, 0.0),
            (3.0, 3.0),
            (1.0, 4.0),
            // The newest value is held.
            (0.0, 4.0),
        ];
        assert_eq!(points, expected);
        assert_eq!(outline_at(0, &[]), [(300.0, 0.0), (0.0, 0.0)]);
    }

    #[test]
    fn old_values_are_not_held() {
        // The first reading is from before the window, so nothing is missing there.
        let points = outline_at(301, &[(0, 1.0)]);
        assert_eq!(points, [(301.0, 1.0), (301.0, 0.0), (0.0, 0.0)]);
    }
}
