use gtk4_layer_shell::Edge;
use relm4::gtk::{
    self,
    cairo::{Context, LineCap, LineJoin, Operator, RectangleInt, Region},
    glib::{self, object_subclass},
    prelude::*,
    subclass::prelude::*,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone)]
pub struct FrameStyle {
    pub draw_frame: bool,
    pub border_radius: f64,
    pub background_rgba: (f64, f64, f64, f64),
    pub border_rgba: (f64, f64, f64, f64),
    pub border_width: f64,
    pub left_thickness: f64,
    pub right_thickness: f64,
    pub top_thickness: f64,
    pub bottom_thickness: f64,
    pub left_top_expander_height: f64,
    pub right_top_expander_height: f64,
    pub right_bottom_expander_height: f64,
    pub left_bottom_expander_height: f64,
    pub left_expander_width: f64,
    pub right_expander_width: f64,
    pub top_revealer_size: (f64, f64),
    pub bottom_revealer_size: (f64, f64),
    pub top_left_revealer_size: (f64, f64),
    pub top_right_revealer_size: (f64, f64),
    pub bottom_left_revealer_size: (f64, f64),
    pub bottom_right_revealer_size: (f64, f64),
}

impl Default for FrameStyle {
    fn default() -> Self {
        Self {
            draw_frame: true,
            border_radius: 24.0,
            background_rgba: (0.0, 0.0, 0.0, 1.0),
            border_rgba: (1.0, 1.0, 1.0, 1.0),
            border_width: 2.0,
            left_thickness: 50.0,
            right_thickness: 50.0,
            top_thickness: 50.0,
            bottom_thickness: 50.0,
            left_top_expander_height: 0.0,
            right_top_expander_height: 0.0,
            left_bottom_expander_height: 0.0,
            right_bottom_expander_height: 0.0,
            left_expander_width: 0.0,
            right_expander_width: 0.0,
            top_revealer_size: (0.0, 0.0),
            bottom_revealer_size: (0.0, 0.0),
            top_left_revealer_size: (0.0, 0.0),
            top_right_revealer_size: (0.0, 0.0),
            bottom_left_revealer_size: (0.0, 0.0),
            bottom_right_revealer_size: (0.0, 0.0),
        }
    }
}

// ---------------------------------------------------------------------------
// CSS custom-property helpers
// ---------------------------------------------------------------------------

fn collect_css_vars(css: &str) -> HashMap<String, String> {
    let mut vars = HashMap::new();
    for line in css.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("--")
            && let Some((name, value)) = rest.split_once(':')
        {
            let name = format!("--{}", name.trim());
            let value = value.trim().trim_end_matches(';').trim().to_string();
            vars.insert(name, value);
        }
    }
    vars
}

fn resolve_var<'a>(value: &'a str, vars: &'a HashMap<String, String>) -> &'a str {
    let trimmed = value.trim();
    if let Some(inner) = trimmed
        .strip_prefix("var(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let var_name = inner.trim();
        if let Some(resolved) = vars.get(var_name) {
            return resolve_var(resolved, vars);
        }
    }
    trimmed
}

fn parse_color(s: &str) -> Option<(f64, f64, f64, f64)> {
    let s = s.trim();

    if let Some(hex) = s.strip_prefix('#') {
        return parse_hex_color(hex);
    }

    if let Some(inner) = s.strip_prefix("rgba(").and_then(|s| s.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').collect();
        if parts.len() == 4 {
            let r = parse_channel(parts[0])?;
            let g = parse_channel(parts[1])?;
            let b = parse_channel(parts[2])?;
            let a = parse_channel(parts[3])?;
            return Some((r, g, b, a));
        }
    }

    if let Some(inner) = s.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').collect();
        if parts.len() == 3 {
            let r = parse_channel(parts[0])?;
            let g = parse_channel(parts[1])?;
            let b = parse_channel(parts[2])?;
            return Some((r, g, b, 1.0));
        }
    }

    None
}

fn parse_channel(s: &str) -> Option<f64> {
    let s = s.trim();
    let v: f64 = s.parse().ok()?;
    if v > 1.0 {
        Some((v / 255.0).clamp(0.0, 1.0))
    } else {
        Some(v.clamp(0.0, 1.0))
    }
}

fn parse_hex_color(hex: &str) -> Option<(f64, f64, f64, f64)> {
    let hex = hex.trim();
    match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()? as f64 / 255.0;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()? as f64 / 255.0;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()? as f64 / 255.0;
            Some((r, g, b, 1.0))
        }
        4 => {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()? as f64 / 255.0;
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()? as f64 / 255.0;
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()? as f64 / 255.0;
            let a = u8::from_str_radix(&hex[3..4].repeat(2), 16).ok()? as f64 / 255.0;
            Some((r, g, b, a))
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()? as f64 / 255.0;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()? as f64 / 255.0;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()? as f64 / 255.0;
            Some((r, g, b, 1.0))
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()? as f64 / 255.0;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()? as f64 / 255.0;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()? as f64 / 255.0;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()? as f64 / 255.0;
            Some((r, g, b, a))
        }
        _ => None,
    }
}

fn parse_number(s: &str) -> Option<f64> {
    s.trim().trim_end_matches("px").parse().ok()
}

fn apply_css_vars(style: &mut FrameStyle, vars: &HashMap<String, String>) {
    if let Some(raw) = vars.get("--frame-bg") {
        let resolved = resolve_var(raw, vars);
        if let Some(c) = parse_color(resolved) {
            style.background_rgba = c;
        }
    }

    if let Some(raw) = vars.get("--frame-border") {
        let resolved = resolve_var(raw, vars);
        if let Some(c) = parse_color(resolved) {
            style.border_rgba = c;
        }
    }

    if let Some(raw) = vars.get("--frame-border-width") {
        let resolved = resolve_var(raw, vars);
        if let Some(n) = parse_number(resolved) {
            style.border_width = n;
        }
    }

    if let Some(raw) = vars.get("--frame-border-radius") {
        let resolved = resolve_var(raw, vars);
        if let Some(n) = parse_number(resolved) {
            style.border_radius = n;
        }
    }
}

fn hash_str(s: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

// ---------------------------------------------------------------------------
// Frame geometry
// ---------------------------------------------------------------------------
//
// The frame is described as a list of solid rectangles: the bars along the
// window's edges and the menus attached to them.  They may touch or overlap in
// any way.  `trace_open_area` merges them and returns the outline of whatever
// they leave uncovered (the "hole" the windows show through), and
// `trace_rounded_polygon` draws that outline with rounded corners.
//
// So to add something to the frame, add its rectangle to `solid_rects`.  The
// outline and the input region both follow from it.

type Point = (f64, f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Rect {
    fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        }
    }

    fn is_empty(&self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }

    fn contains(&self, x: f64, y: f64) -> bool {
        self.left < x && x < self.right && self.top < y && y < self.bottom
    }
}

/// The area between the bars and the side menus' columns.
///
/// `left_thickness` / `right_thickness` include the side menu next to the bar.
fn hole_rect(style: &FrameStyle, window_width: f64, window_height: f64) -> Rect {
    Rect::new(
        style.left_thickness,
        style.top_thickness,
        (window_width - style.left_thickness - style.right_thickness).max(0.0),
        (window_height - style.top_thickness - style.bottom_thickness).max(0.0),
    )
}

/// Horizontal center of the top and bottom center menus.
///
/// This has to match the layout in `Frame`: the top and bottom menus of each
/// corner share a column that is as wide as the wider of the two, and the
/// center menus are centered in what's left over.  So a bottom corner menu also
/// shifts the top menu, and vice versa.  That is visible while switching between
/// them, when one is closing as the other opens.
fn center_menu_x(style: &FrameStyle, hole: &Rect) -> f64 {
    let left_column = style
        .top_left_revealer_size
        .0
        .max(style.bottom_left_revealer_size.0);
    let right_column = style
        .top_right_revealer_size
        .0
        .max(style.bottom_right_revealer_size.0);
    (hole.left + left_column + hole.right - right_column) / 2.0
}

/// The sections of each bar that is split up, or `None` for a solid bar.
#[derive(Debug, Default)]
struct BarSections {
    top: Option<Vec<Rect>>,
    bottom: Option<Vec<Rect>>,
    left: Option<Vec<Rect>>,
    right: Option<Vec<Rect>>,
}

/// Every solid part of the frame.
///
/// Solid bars are always included, even when they have no thickness, because
/// the border is still drawn along that edge of the window.
fn solid_rects(
    style: &FrameStyle,
    sections: BarSections,
    window_width: f64,
    window_height: f64,
) -> Vec<Rect> {
    let hole = hole_rect(style, window_width, window_height);
    let hole_height = hole.bottom - hole.top;

    // The side menus sit between their bar and the hole.  The expanders are the
    // empty space above and below them.
    let left_menu_width = style.left_expander_width;
    let right_menu_width = style.right_expander_width;
    let left_bar_width = (hole.left - left_menu_width).max(0.0);
    let right_bar_x = (hole.right + right_menu_width).min(window_width);

    let bars = [
        (sections.top, Rect::new(0.0, 0.0, window_width, hole.top)),
        (
            sections.bottom,
            Rect::new(0.0, hole.bottom, window_width, window_height - hole.bottom),
        ),
        (
            sections.left,
            Rect::new(0.0, hole.top, left_bar_width, hole_height),
        ),
        (
            sections.right,
            Rect::new(
                right_bar_x,
                hole.top,
                window_width - right_bar_x,
                hole_height,
            ),
        ),
    ];
    let mut rects: Vec<Rect> = bars
        .into_iter()
        .flat_map(|(sections, bar)| sections.unwrap_or_else(|| vec![bar]))
        .collect();

    let center = center_menu_x(style, &hole);
    let (top_width, top_height) = style.top_revealer_size;
    let (bottom_width, bottom_height) = style.bottom_revealer_size;
    let (top_left_width, top_left_height) = style.top_left_revealer_size;
    let (top_right_width, top_right_height) = style.top_right_revealer_size;
    let (bottom_left_width, bottom_left_height) = style.bottom_left_revealer_size;
    let (bottom_right_width, bottom_right_height) = style.bottom_right_revealer_size;

    let menus = [
        // Left and right
        Rect::new(
            hole.left - left_menu_width,
            hole.top + style.left_top_expander_height,
            left_menu_width,
            hole_height - style.left_top_expander_height - style.left_bottom_expander_height,
        ),
        Rect::new(
            hole.right,
            hole.top + style.right_top_expander_height,
            right_menu_width,
            hole_height - style.right_top_expander_height - style.right_bottom_expander_height,
        ),
        // Top and bottom
        Rect::new(center - top_width / 2.0, hole.top, top_width, top_height),
        Rect::new(
            center - bottom_width / 2.0,
            hole.bottom - bottom_height,
            bottom_width,
            bottom_height,
        ),
        // Corners
        Rect::new(hole.left, hole.top, top_left_width, top_left_height),
        Rect::new(
            hole.right - top_right_width,
            hole.top,
            top_right_width,
            top_right_height,
        ),
        Rect::new(
            hole.left,
            hole.bottom - bottom_left_height,
            bottom_left_width,
            bottom_left_height,
        ),
        Rect::new(
            hole.right - bottom_right_width,
            hole.bottom - bottom_right_height,
            bottom_right_width,
            bottom_right_height,
        ),
    ];
    rects.extend(menus.into_iter().filter(|menu| !menu.is_empty()));
    rects
}

/// Sorted, distinct grid lines within `0..=max`.
fn grid_lines(values: impl Iterator<Item = f64>, max: f64) -> Vec<f64> {
    let mut lines: Vec<f64> = values
        .map(|v| v.clamp(0.0, max))
        .chain([0.0, max])
        .collect();
    lines.sort_by(f64::total_cmp);
    lines.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    lines
}

/// Outline the parts of the window that aren't covered by any of `solids`.
///
/// Every separate area gets its own polygon, in clockwise order.  A solid that
/// floats inside an area becomes a counterclockwise polygon, so filling them all
/// with the nonzero winding rule leaves it out.
///
/// The rectangles' edges split the window into a grid where every cell is either
/// fully solid or fully open.  The outline is made of the cell sides that
/// separate the two, walked with the open side on the right.
fn trace_open_area(solids: &[Rect], window_width: f64, window_height: f64) -> Vec<Vec<Point>> {
    // Directions are numbered clockwise, so adding 1 is a right turn.
    const RIGHT: usize = 0;
    const DOWN: usize = 1;
    const LEFT: usize = 2;
    const UP: usize = 3;

    let xs = grid_lines(solids.iter().flat_map(|r| [r.left, r.right]), window_width);
    let ys = grid_lines(solids.iter().flat_map(|r| [r.top, r.bottom]), window_height);
    let columns = xs.len() - 1;
    let rows = ys.len() - 1;

    let mut open = vec![false; columns * rows];
    for row in 0..rows {
        for column in 0..columns {
            let x = (xs[column] + xs[column + 1]) / 2.0;
            let y = (ys[row] + ys[row + 1]) / 2.0;
            open[row * columns + column] = !solids.iter().any(|r| r.contains(x, y));
        }
    }
    // Everything outside of the window counts as solid.
    let is_open = |column: Option<usize>, row: Option<usize>| match (column, row) {
        (Some(column), Some(row)) if column < columns && row < rows => open[row * columns + column],
        _ => false,
    };

    // For each grid point, the directions in which an outline leaves it.
    let stride = columns + 1;
    let mut edges = vec![[false; 4]; stride * (rows + 1)];
    for row in 0..rows {
        for column in 0..columns {
            if !is_open(Some(column), Some(row)) {
                continue;
            }
            let top_left = row * stride + column;
            let bottom_left = top_left + stride;
            if !is_open(Some(column), row.checked_sub(1)) {
                edges[top_left][RIGHT] = true;
            }
            if !is_open(Some(column + 1), Some(row)) {
                edges[top_left + 1][DOWN] = true;
            }
            if !is_open(Some(column), Some(row + 1)) {
                edges[bottom_left + 1][LEFT] = true;
            }
            if !is_open(column.checked_sub(1), Some(row)) {
                edges[bottom_left][UP] = true;
            }
        }
    }

    let mut polygons = Vec::new();
    for start in 0..edges.len() {
        for start_direction in [RIGHT, DOWN, LEFT, UP] {
            if !edges[start][start_direction] {
                continue;
            }

            let mut polygon = Vec::new();
            let mut point = start;
            let mut direction = start_direction;
            loop {
                point = match direction {
                    RIGHT => point + 1,
                    DOWN => point + stride,
                    LEFT => point - 1,
                    _ => point - stride,
                };

                // Two open areas can touch at just a corner.  Preferring the right
                // turn stays in the current one, which keeps them separate.
                let next = [direction + 1, direction, direction + 3]
                    .map(|d| d % 4)
                    .into_iter()
                    .find(|d| edges[point][*d])
                    .expect("outlines are closed");
                if next != direction {
                    polygon.push((xs[point % stride], ys[point / stride]));
                }

                // The start edge is removed last, so this always gets back to it.
                edges[point][next] = false;
                if point == start && next == start_direction {
                    break;
                }
                direction = next;
            }
            polygons.push(polygon);
        }
    }
    polygons
}

/// Replace the current path with all of the hole's polygons.
fn trace_hole(cr: &Context, polygons: &[Vec<Point>], max_radius: f64) {
    cr.new_path();
    for polygon in polygons {
        trace_rounded_polygon(cr, polygon, max_radius);
    }
}

/// Determine the cross product z-component at vertex `current`.
/// Positive = left turn (convex in CW winding).
/// Negative = right turn (concave in CW winding).
fn cross_z(previous: (f64, f64), current: (f64, f64), next: (f64, f64)) -> f64 {
    let incoming = (current.0 - previous.0, current.1 - previous.1);
    let outgoing = (next.0 - current.0, next.1 - current.1);
    incoming.0 * outgoing.1 - incoming.1 * outgoing.0
}

/// Append the polygon to the current path with rounded corners.
///
/// At each vertex the turn direction is computed via cross product:
///   - CW convex (cross > 0): standard `arc`
///   - CW concave (cross < 0): `arc_negative`
///   - Collinear: skip
///
/// Radii are clamped so adjacent corners don't overlap on shared edges.
fn trace_rounded_polygon(cr: &Context, vertices: &[(f64, f64)], max_radius: f64) {
    let vertex_count = vertices.len();
    if vertex_count < 3 {
        return;
    }

    // Remove collinear points (where the path continues in the same direction)
    let mut cleaned: Vec<(f64, f64)> = Vec::with_capacity(vertex_count);
    for i in 0..vertex_count {
        let previous = vertices[(i + vertex_count - 1) % vertex_count];
        let current = vertices[i];
        let next = vertices[(i + 1) % vertex_count];
        if cross_z(previous, current, next).abs() > 1e-6 {
            cleaned.push(current);
        }
    }

    let vertex_count = cleaned.len();
    if vertex_count < 3 {
        return;
    }

    // Compute radius for each corner, clamped by adjacent edge lengths
    let mut radii: Vec<f64> = Vec::with_capacity(vertex_count);
    for i in 0..vertex_count {
        let previous = cleaned[(i + vertex_count - 1) % vertex_count];
        let current = cleaned[i];
        let next = cleaned[(i + 1) % vertex_count];

        let incoming_length =
            ((current.0 - previous.0).powi(2) + (current.1 - previous.1).powi(2)).sqrt();
        let outgoing_length = ((next.0 - current.0).powi(2) + (next.1 - current.1).powi(2)).sqrt();

        radii.push(
            max_radius
                .min(incoming_length / 2.0)
                .min(outgoing_length / 2.0),
        );
    }

    // Ensure adjacent corners don't overlap on shared edges
    for i in 0..vertex_count {
        let next_index = (i + 1) % vertex_count;
        let edge_length = {
            let (x0, y0) = cleaned[i];
            let (x1, y1) = cleaned[next_index];
            ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt()
        };
        let combined_radii = radii[i] + radii[next_index];
        if combined_radii > edge_length && combined_radii > 1e-6 {
            let scale = edge_length / combined_radii;
            radii[i] *= scale;
            radii[next_index] *= scale;
        }
    }

    for i in 0..vertex_count {
        let previous = cleaned[(i + vertex_count - 1) % vertex_count];
        let current = cleaned[i];
        let next = cleaned[(i + 1) % vertex_count];
        let radius = radii[i];

        if radius < 1e-6 {
            if i == 0 {
                cr.move_to(current.0, current.1);
            } else {
                cr.line_to(current.0, current.1);
            }
            continue;
        }

        let incoming_length =
            ((current.0 - previous.0).powi(2) + (current.1 - previous.1).powi(2)).sqrt();
        let outgoing_length = ((next.0 - current.0).powi(2) + (next.1 - current.1).powi(2)).sqrt();

        if incoming_length < 1e-9 || outgoing_length < 1e-9 {
            if i == 0 {
                cr.move_to(current.0, current.1);
            } else {
                cr.line_to(current.0, current.1);
            }
            continue;
        }

        let incoming_dir_x = (current.0 - previous.0) / incoming_length;
        let incoming_dir_y = (current.1 - previous.1) / incoming_length;
        let outgoing_dir_x = (next.0 - current.0) / outgoing_length;
        let outgoing_dir_y = (next.1 - current.1) / outgoing_length;

        // Tangent points where arc meets edges
        let tangent_incoming = (
            current.0 - incoming_dir_x * radius,
            current.1 - incoming_dir_y * radius,
        );
        let tangent_outgoing = (
            current.0 + outgoing_dir_x * radius,
            current.1 + outgoing_dir_y * radius,
        );

        let cross = incoming_dir_x * outgoing_dir_y - incoming_dir_y * outgoing_dir_x;

        // Normal pointing toward arc center
        let (normal_x, normal_y) = if cross > 0.0 {
            (-incoming_dir_y, incoming_dir_x)
        } else {
            (incoming_dir_y, -incoming_dir_x)
        };

        let arc_center = (
            tangent_incoming.0 + normal_x * radius,
            tangent_incoming.1 + normal_y * radius,
        );

        let angle_start =
            (tangent_incoming.1 - arc_center.1).atan2(tangent_incoming.0 - arc_center.0);
        let angle_end =
            (tangent_outgoing.1 - arc_center.1).atan2(tangent_outgoing.0 - arc_center.0);

        if i == 0 {
            cr.move_to(tangent_incoming.0, tangent_incoming.1);
        } else {
            cr.line_to(tangent_incoming.0, tangent_incoming.1);
        }

        if cross > 0.0 {
            cr.arc(arc_center.0, arc_center.1, radius, angle_start, angle_end);
        } else {
            cr.arc_negative(arc_center.0, arc_center.1, radius, angle_start, angle_end);
        }
    }

    cr.close_path();
}

// --- Subclass internals ---

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct FrameDrawWidget {
        pub(super) style: RefCell<FrameStyle>,
        pub(super) resolved_style: RefCell<Option<FrameStyle>>,
        pub(super) css_hash: Cell<u64>,
        /// The section widgets of each bar that is split up.
        pub(super) bar_sections: RefCell<HashMap<Edge, [glib::WeakRef<gtk::Widget>; 3]>>,
    }

    #[object_subclass]
    impl ObjectSubclass for FrameDrawWidget {
        const NAME: &'static str = "FrameDrawWidget";
        type Type = super::FrameDrawWidget;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("frame-draw");
        }
    }

    impl ObjectImpl for FrameDrawWidget {
        fn constructed(&self) {
            self.parent_constructed();
            let widget = self.obj();
            widget.set_hexpand(true);
            widget.set_vexpand(true);
            widget.set_can_focus(false);
            widget.set_can_target(false);
            widget.set_sensitive(false);

            widget.connect_notify(Some("css-classes"), |w, _| {
                w.imp().invalidate_css_cache();
                w.queue_draw();
            });

            if let Some(settings) = gtk::Settings::default() {
                let w = widget.downgrade();
                settings.connect_notify_local(Some("gtk-theme-name"), move |_, _| {
                    if let Some(w) = w.upgrade() {
                        w.imp().invalidate_css_cache();
                        w.queue_draw();
                    }
                });

                let w = widget.downgrade();
                settings.connect_notify_local(
                    Some("gtk-application-prefer-dark-theme"),
                    move |_, _| {
                        if let Some(w) = w.upgrade() {
                            w.imp().invalidate_css_cache();
                            w.queue_draw();
                        }
                    },
                );
            }
        }
    }

    impl WidgetImpl for FrameDrawWidget {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let total_width = widget.width() as f64;
            let total_height = widget.height() as f64;

            if total_width <= 0.0 || total_height <= 0.0 {
                return;
            }

            let style = self.get_resolved_style();

            let solids = solid_rects(&style, self.bar_sections(), total_width, total_height);

            if style.draw_frame {
                let hole = hole_rect(&style, total_width, total_height);
                let border_radius = style.border_radius.clamp(
                    0.0,
                    (hole.right - hole.left).min(hole.bottom - hole.top) / 2.0,
                );
                let polygons = trace_open_area(&solids, total_width, total_height);

                let bounds =
                    gtk::graphene::Rect::new(0.0, 0.0, total_width as f32, total_height as f32);
                let cr = snapshot.append_cairo(&bounds);

                // 1) Paint full background
                cr.set_operator(Operator::Over);
                let (bg_r, bg_g, bg_b, bg_a) = style.background_rgba;
                cr.set_source_rgba(bg_r, bg_g, bg_b, bg_a);
                cr.rectangle(0.0, 0.0, total_width, total_height);
                let _ = cr.fill();

                // 2) Clear the hole
                cr.set_operator(Operator::Clear);
                trace_hole(&cr, &polygons, border_radius);
                let _ = cr.fill();

                // 3) Border
                let (border_r, border_g, border_b, border_a) = style.border_rgba;
                if style.border_width > 0.0 && border_a > 0.0 {
                    cr.set_operator(Operator::Over);
                    trace_hole(&cr, &polygons, border_radius);
                    cr.clip();
                    trace_hole(&cr, &polygons, border_radius);
                    cr.set_source_rgba(border_r, border_g, border_b, border_a);
                    cr.set_line_width(style.border_width * 2.0);
                    cr.set_line_join(LineJoin::Round);
                    cr.set_line_cap(LineCap::Round);
                    let _ = cr.stroke();
                    cr.reset_clip();
                }
            }

            self.update_input_region(&solids, style.border_width);
        }
    }

    impl FrameDrawWidget {
        fn get_resolved_style(&self) -> FrameStyle {
            let widget = self.obj();

            #[allow(deprecated)]
            let ctx = widget.style_context();
            #[allow(deprecated)]
            let css_str = ctx.to_string(gtk::StyleContextPrintFlags::SHOW_STYLE);
            let new_hash = hash_str(css_str.as_str());

            if new_hash != self.css_hash.get() || self.resolved_style.borrow().is_none() {
                let mut style = self.style.borrow().clone();
                let vars = collect_css_vars(css_str.as_str());
                apply_css_vars(&mut style, &vars);

                self.css_hash.set(new_hash);
                *self.resolved_style.borrow_mut() = Some(style);
            }

            self.resolved_style.borrow().clone().unwrap()
        }

        pub(super) fn invalidate_css_cache(&self) {
            self.css_hash.set(0);
            *self.resolved_style.borrow_mut() = None;
        }

        /// Where the sections are right now.  Hidden ones are left out.
        fn bar_sections(&self) -> BarSections {
            let widget = self.obj();
            let sections = self.bar_sections.borrow();
            let rects = |edge: Edge| {
                sections.get(&edge).map(|sections| {
                    sections
                        .iter()
                        .filter_map(|section| section.upgrade())
                        .filter(|section| section.is_mapped())
                        .filter_map(|section| section.compute_bounds(&*widget))
                        .map(|b| {
                            Rect::new(
                                b.x() as f64,
                                b.y() as f64,
                                b.width() as f64,
                                b.height() as f64,
                            )
                        })
                        .filter(|rect| !rect.is_empty())
                        .collect()
                })
            };
            BarSections {
                top: rects(Edge::Top),
                bottom: rects(Edge::Bottom),
                left: rects(Edge::Left),
                right: rects(Edge::Right),
            }
        }

        /// Take input on the frame (including its border) and let everything else
        /// through to the windows behind it.
        fn update_input_region(&self, solids: &[Rect], border_width: f64) {
            let widget = self.obj();

            let Some(surface) = widget.native().and_then(|native| native.surface()) else {
                return;
            };

            let window = RectangleInt::new(0, 0, widget.width(), widget.height());
            let region = Region::create();
            for solid in solids {
                // The border is drawn just outside of the solid parts.
                let left = (solid.left - border_width).floor() as i32;
                let top = (solid.top - border_width).floor() as i32;
                let right = (solid.right + border_width).ceil() as i32;
                let bottom = (solid.bottom + border_width).ceil() as i32;
                if right > left && bottom > top {
                    let _ = region.union_rectangle(&RectangleInt::new(
                        left,
                        top,
                        right - left,
                        bottom - top,
                    ));
                }
            }
            let _ = region.intersect_rectangle(&window);

            surface.set_input_region(Some(&region));
        }
    }
}

// --- Public wrapper ---

glib::wrapper! {
    pub struct FrameDrawWidget(ObjectSubclass<imp::FrameDrawWidget>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl FrameDrawWidget {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    pub fn update_style(&self, f: impl FnOnce(&mut FrameStyle)) {
        f(&mut self.imp().style.borrow_mut());
        self.imp().invalidate_css_cache();
        self.queue_draw();
    }

    pub fn set_style(&self, style: FrameStyle) {
        *self.imp().style.borrow_mut() = style;
        self.imp().invalidate_css_cache();
        self.queue_draw();
    }

    /// Split a bar up into its section widgets, or make it solid again with `None`.
    pub fn set_bar_sections(&self, edge: Edge, sections: Option<[gtk::Widget; 3]>) {
        let mut bars = self.imp().bar_sections.borrow_mut();
        match sections {
            Some(sections) => bars.insert(edge, sections.map(|section| section.downgrade())),
            None => bars.remove(&edge),
        };
        drop(bars);
        self.queue_draw();
    }

    pub fn set_draw_frame(&self, draw: bool) {
        self.imp().style.borrow_mut().draw_frame = draw;
        self.imp().invalidate_css_cache();
        self.queue_draw();
    }

    pub fn border_width(&self) -> f64 {
        self.imp().style.borrow().border_width
    }

    pub fn border_radius(&self) -> f64 {
        self.imp().style.borrow().border_radius
    }

    pub fn set_border_width(&self, width: f64) {
        self.imp().style.borrow_mut().border_width = width;
        self.imp().invalidate_css_cache();
        self.queue_draw();
    }

    pub fn set_border_radius(&self, radius: f64) {
        self.imp().style.borrow_mut().border_radius = radius;
        self.imp().invalidate_css_cache();
        self.queue_draw();
    }
}

impl Default for FrameDrawWidget {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: (f64, f64) = (2000.0, 1000.0);

    /// The hole is 1000x900 at (500, 40).
    fn base_style() -> FrameStyle {
        FrameStyle {
            left_thickness: 500.0,
            right_thickness: 500.0,
            top_thickness: 40.0,
            bottom_thickness: 60.0,
            ..Default::default()
        }
    }

    fn outline(style: &FrameStyle) -> Vec<Vec<Point>> {
        trace_open_area(
            &solid_rects(style, BarSections::default(), WINDOW.0, WINDOW.1),
            WINDOW.0,
            WINDOW.1,
        )
    }

    /// Shoelace area.
    fn area(polygon: &[Point]) -> f64 {
        let n = polygon.len();
        (0..n)
            .map(|i| {
                let ((x0, y0), (x1, y1)) = (polygon[i], polygon[(i + 1) % n]);
                x0 * y1 - x1 * y0
            })
            .sum::<f64>()
            .abs()
            / 2.0
    }

    /// A bottom corner menu takes up its whole column, so it shifts the top menu too.
    #[test]
    fn top_menu_is_centered_beside_bottom_corner_menu() {
        let style = FrameStyle {
            top_revealer_size: (400.0, 60.0),
            bottom_right_revealer_size: (300.0, 200.0),
            ..base_style()
        };
        let polygons = outline(&style);

        // The 700px left of the bottom right menu span 500..1200.
        assert!(polygons[0].contains(&(650.0, 100.0)));
        assert!(polygons[0].contains(&(1050.0, 100.0)));
    }

    /// For every mix of corner menu and expander sizes, the outline must stay
    /// axis-aligned (no diagonals), have no repeated points, and enclose exactly
    /// the hole plus the expanders minus the menus.
    #[test]
    fn hole_is_rectilinear_for_all_menu_combinations() {
        // None, shorter than, equal to and taller than the 200px expander.
        let revealers = [(0.0, 0.0), (300.0, 80.0), (300.0, 200.0), (300.0, 350.0)];
        let expanders = [0.0, 200.0];

        for i in 0..revealers.len().pow(4) {
            let revealer = |corner: u32| revealers[(i / 4usize.pow(corner)) % 4];
            for left in [0.0, 5.0, 410.0] {
                for right in [0.0, 5.0, 410.0] {
                    for top in expanders {
                        for bottom in expanders {
                            let style = FrameStyle {
                                top_left_revealer_size: revealer(0),
                                top_right_revealer_size: revealer(1),
                                bottom_left_revealer_size: revealer(2),
                                bottom_right_revealer_size: revealer(3),
                                top_revealer_size: (100.0, 60.0),
                                bottom_revealer_size: (100.0, 60.0),
                                left_expander_width: left,
                                right_expander_width: right,
                                left_top_expander_height: top,
                                right_top_expander_height: top,
                                left_bottom_expander_height: bottom,
                                right_bottom_expander_height: bottom,
                                ..base_style()
                            };
                            let polygons = outline(&style);

                            for polygon in &polygons {
                                for (j, a) in polygon.iter().enumerate() {
                                    let b = polygon[(j + 1) % polygon.len()];
                                    assert!(
                                        (a.0 == b.0) != (a.1 == b.1),
                                        "bad edge {a:?} -> {b:?} for {style:?}"
                                    );
                                }
                            }

                            let menus: f64 = (0..4).map(|c| revealer(c).0 * revealer(c).1).sum();
                            let expected = 1000.0 * 900.0 - menus - 2.0 * 6000.0
                                + (left + right) * (top + bottom);
                            let actual: f64 = polygons.iter().map(|p| area(p)).sum();
                            assert!(
                                (actual - expected).abs() < 1e-6,
                                "area {actual} != {expected} for {style:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// Areas that only touch at a corner are separate, so each gets its own
    /// rounded corners there.
    #[test]
    fn areas_touching_at_a_corner_stay_separate() {
        let solids = [
            Rect::new(0.0, 0.0, 50.0, 50.0),
            Rect::new(50.0, 50.0, 50.0, 50.0),
        ];
        let polygons = trace_open_area(&solids, 100.0, 100.0);
        assert_eq!(polygons.len(), 2);
        assert!(polygons.iter().all(|p| p.len() == 4 && area(p) == 2500.0));
    }

    /// Overlapping solids merge, and a floating one is cut out of the hole.
    #[test]
    fn solids_merge_and_can_float() {
        let solids = [
            Rect::new(20.0, 20.0, 30.0, 30.0),
            Rect::new(40.0, 20.0, 30.0, 30.0),
        ];
        let polygons = trace_open_area(&solids, 100.0, 100.0);
        assert_eq!(polygons.len(), 2);
        assert_eq!(area(&polygons[0]), 10000.0);
        assert_eq!(area(&polygons[1]), 1500.0);
    }

    /// Only the sections of a split bar are solid, not the space between them.
    #[test]
    fn split_bar_is_open_between_sections() {
        let sections = BarSections {
            top: Some(vec![
                Rect::new(0.0, 0.0, 200.0, 40.0),
                Rect::new(900.0, 0.0, 200.0, 40.0),
            ]),
            ..Default::default()
        };
        let solids = solid_rects(&base_style(), sections, WINDOW.0, WINDOW.1);
        let covered = |x, y| solids.iter().any(|r| r.contains(x, y));
        assert!(covered(100.0, 20.0));
        assert!(covered(1000.0, 20.0));
        assert!(!covered(500.0, 20.0));
        // The other bars are still solid.
        assert!(covered(100.0, 500.0));
        assert!(covered(1000.0, 970.0));
    }

    #[test]
    fn fully_covered_window_has_no_outline() {
        assert!(trace_open_area(&[Rect::new(0.0, 0.0, 100.0, 100.0)], 100.0, 100.0).is_empty());
    }
}
