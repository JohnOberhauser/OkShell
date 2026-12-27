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
// Polygon-based hole path algorithm
// ---------------------------------------------------------------------------
//
// The hole is described as a polygon of (x, y) vertices in clockwise order.
// `build_hole_polygons` collects all the vertices based on which features
// are active.  `trace_rounded_polygon` then traces the path with rounded
// corners, automatically determining convex vs concave at each vertex.
//
// Understanding the layout:
//
//   left_thickness includes the left bar + left revealer (menu) width.
//   right_thickness includes the right bar + right revealer width.
//   top_thickness / bottom_thickness include the top/bottom bar heights.
//
//   The inner hole rectangle is:
//     hole_x = left_thickness,  hole_y = top_thickness
//     hole_width  = total_w - left_thickness - right_thickness
//     hole_height = total_h - top_thickness - bottom_thickness
//
//   left_expander_width / right_expander_width: the width of the side
//   menus (revealers).  These are already accounted for in left/right
//   thickness.  The expander HEIGHTS represent empty space (no menu
//   content) above/below the menu within that revealer area.  These
//   empty regions are "negative space" — the hole extends leftward
//   into them.
//
//   So the left side has two notches extending LEFT from the hole edge:
//     Top-left notch:  from hole_y to hole_y + left_top_expander_height,
//                      width = left_expander_width, going left from hole_x
//     Bottom-left notch: from hole_y + hole_height - left_bottom_expander_height
//                         to hole_y + hole_height,
//                         width = left_expander_width, going left from hole_x
//
//   Same pattern mirrored for the right side (extending right from hole_x + hole_width).
//
//   Revealers (top, bottom, top_left, top_right, bottom_left, bottom_right)
//   create inward notches that poke INTO the hole from the top/bottom edges.
//   The frame is painted over these areas.  Corner revealers are anchored
//   flush with the hole's left/right edge.
//
//   A corner revealer that is at least as tall as the expander next to it
//   seals that expander off from the hole.  The expander is then its own
//   separate polygon.

type Point = (f64, f64);

/// One corner of the hole, along with the menus that touch it.
struct HoleCorner {
    /// The corner of the main hole rectangle.
    x: f64,
    y: f64,
    /// Horizontal direction pointing out of the hole (-1 = left, 1 = right).
    outward_x: f64,
    /// Vertical direction pointing into the hole (1 = down, -1 = up).
    inward_y: f64,
    /// Size of the corner menu, which is painted over the hole.
    revealer: (f64, f64),
    /// Size of the empty space between this corner and the side menu, which
    /// extends the hole outward.
    expander: (f64, f64),
}

impl HoleCorner {
    /// Outline of this corner, ordered from the horizontal (top/bottom) edge
    /// to the vertical (left/right) edge.
    ///
    /// When the corner menu is at least as tall as the expander, it seals the
    /// expander off from the main hole.  The expander can't be part of the main
    /// outline then, so it is pushed to `pockets` as its own polygon.
    fn trace(&self, pockets: &mut Vec<Vec<Point>>) -> Vec<Point> {
        let (revealer_width, revealer_height) = self.revealer;
        let (expander_width, expander_height) = self.expander;
        let has_revealer = revealer_width > 0.0 && revealer_height > 0.0;
        let has_expander = expander_width > 0.0 && expander_height > 0.0;

        let inner_x = self.x - self.outward_x * revealer_width;
        let outer_x = self.x + self.outward_x * expander_width;
        let revealer_y = self.y + self.inward_y * revealer_height;
        let expander_y = self.y + self.inward_y * expander_height;

        let corner = (self.x, self.y);
        let expander_detour = [
            (outer_x, self.y),
            (outer_x, expander_y),
            (self.x, expander_y),
        ];

        let mut points = Vec::with_capacity(7);
        if has_revealer {
            points.extend([
                (inner_x, self.y),
                (inner_x, revealer_y),
                (self.x, revealer_y),
            ]);
        }

        if !has_expander {
            if !has_revealer {
                points.push(corner);
            }
        } else if !has_revealer {
            points.extend(expander_detour);
        } else if expander_height > revealer_height {
            // The expander is still reachable below the corner menu: go back up
            // the menu's outer side and around the expander.
            points.push(corner);
            points.extend(expander_detour);
        } else {
            let mut pocket = vec![corner];
            pocket.extend(expander_detour);
            pockets.push(pocket);
        }

        points
    }
}

/// Horizontal center of the top and bottom center menus.
///
/// This has to match the layout in `Frame`: the top and bottom menus of each
/// corner share a column that is as wide as the wider of the two, and the
/// center menus are centered in what's left over.  So a bottom corner menu also
/// shifts the top menu, and vice versa.  That is visible while switching between
/// them, when one is closing as the other opens.
fn center_menu_x(style: &FrameStyle, hole_x: f64, hole_width: f64) -> f64 {
    let left_column = style
        .top_left_revealer_size
        .0
        .max(style.bottom_left_revealer_size.0);
    let right_column = style
        .top_right_revealer_size
        .0
        .max(style.bottom_right_revealer_size.0);
    hole_x + (left_column + hole_width - right_column) / 2.0
}

/// Build the polygons that make up the hole.
///
/// The first is the main hole, in clockwise order.  Any others are expander
/// areas that a corner menu has cut off from it.
fn build_hole_polygons(
    style: &FrameStyle,
    hole_x: f64,
    hole_y: f64,
    hole_width: f64,
    hole_height: f64,
) -> Vec<Vec<Point>> {
    let hole_right = hole_x + hole_width;
    let hole_bottom = hole_y + hole_height;

    let mut pockets = Vec::new();

    let mut top_left = HoleCorner {
        x: hole_x,
        y: hole_y,
        outward_x: -1.0,
        inward_y: 1.0,
        revealer: style.top_left_revealer_size,
        expander: (style.left_expander_width, style.left_top_expander_height),
    }
    .trace(&mut pockets);
    let top_right = HoleCorner {
        x: hole_right,
        y: hole_y,
        outward_x: 1.0,
        inward_y: 1.0,
        revealer: style.top_right_revealer_size,
        expander: (style.right_expander_width, style.right_top_expander_height),
    }
    .trace(&mut pockets);
    let mut bottom_right = HoleCorner {
        x: hole_right,
        y: hole_bottom,
        outward_x: 1.0,
        inward_y: -1.0,
        revealer: style.bottom_right_revealer_size,
        expander: (
            style.right_expander_width,
            style.right_bottom_expander_height,
        ),
    }
    .trace(&mut pockets);
    let bottom_left = HoleCorner {
        x: hole_x,
        y: hole_bottom,
        outward_x: -1.0,
        inward_y: -1.0,
        revealer: style.bottom_left_revealer_size,
        expander: (style.left_expander_width, style.left_bottom_expander_height),
    }
    .trace(&mut pockets);

    // Walking clockwise, these two corners are entered from their vertical edge.
    top_left.reverse();
    bottom_right.reverse();

    let mut outline = top_left;

    let center = center_menu_x(style, hole_x, hole_width);

    // Center top revealer: inward notch centered between the corner columns.
    let (top_width, top_height) = style.top_revealer_size;
    if top_width > 0.0 && top_height > 0.0 {
        let (left, right) = (center - top_width / 2.0, center + top_width / 2.0);
        outline.extend([
            (left, hole_y),
            (left, hole_y + top_height),
            (right, hole_y + top_height),
            (right, hole_y),
        ]);
    }

    outline.extend(top_right);
    outline.extend(bottom_right);

    // Center bottom revealer: same centering as the top.
    let (bottom_width, bottom_height) = style.bottom_revealer_size;
    if bottom_width > 0.0 && bottom_height > 0.0 {
        let (left, right) = (center - bottom_width / 2.0, center + bottom_width / 2.0);
        outline.extend([
            (right, hole_bottom),
            (right, hole_bottom - bottom_height),
            (left, hole_bottom - bottom_height),
            (left, hole_bottom),
        ]);
    }

    outline.extend(bottom_left);

    let mut polygons = vec![outline];
    polygons.append(&mut pockets);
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

            let total_top_thickness = style.top_thickness;
            let total_bottom_thickness = style.bottom_thickness;
            let total_left_thickness = style.left_thickness;
            let total_right_thickness = style.right_thickness;

            let hole_x = total_left_thickness;
            let hole_y = total_top_thickness;
            let hole_width = (total_width - total_left_thickness - total_right_thickness).max(0.0);
            let hole_height =
                (total_height - total_top_thickness - total_bottom_thickness).max(0.0);
            let border_radius = style
                .border_radius
                .clamp(0.0, hole_width.min(hole_height) / 2.0);

            let polygons = build_hole_polygons(&style, hole_x, hole_y, hole_width, hole_height);

            if style.draw_frame {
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

            self.update_input_region(
                &style,
                total_width as i32,
                total_height as i32,
                hole_x,
                hole_y,
                hole_width,
                hole_height,
            );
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

        fn update_input_region(
            &self,
            style: &FrameStyle,
            window_width: i32,
            window_height: i32,
            hole_x: f64,
            hole_y: f64,
            hole_width: f64,
            hole_height: f64,
        ) {
            let widget = self.obj();

            let Some(native) = widget.native() else {
                return;
            };
            let Some(surface) = native.surface() else {
                return;
            };

            let hole_left = hole_x.floor().max(0.0) as i32;
            let hole_top = hole_y.floor().max(0.0) as i32;
            let hole_right = (hole_x + hole_width).ceil().min(window_width as f64) as i32;
            let hole_bottom = (hole_y + hole_height).ceil().min(window_height as f64) as i32;

            let region = Region::create();
            region
                .union_rectangle(&RectangleInt::new(0, 0, window_width, window_height))
                .expect("region union");

            let border_width = style.border_width.ceil() as i32;
            let border_width_f = style.border_width;

            // Subtract main hole (inset by border_width so the border stays in the input region)
            region
                .subtract_rectangle(&RectangleInt::new(
                    hole_left + border_width,
                    hole_top + border_width,
                    (hole_right - hole_left - border_width * 2).max(0),
                    (hole_bottom - hole_top - border_width * 2).max(0),
                ))
                .expect("region subtract hole");

            let left_expander_width = style.left_expander_width.ceil() as i32;
            let right_expander_width = style.right_expander_width.ceil() as i32;

            // Subtract side expander negative-space areas (inset by border_width)
            // Left top expander: shrink width from the right (hole edge) by border_width
            subtract_rect(
                &region,
                hole_left - left_expander_width,
                hole_top,
                (left_expander_width - border_width).max(0),
                style.left_top_expander_height.ceil() as i32,
            );
            // Left bottom expander
            subtract_rect(
                &region,
                hole_left - left_expander_width,
                hole_bottom - style.left_bottom_expander_height.ceil() as i32,
                (left_expander_width - border_width).max(0),
                style.left_bottom_expander_height.ceil() as i32,
            );
            // Right top expander: shift x rightward by border_width, shrink width
            subtract_rect(
                &region,
                hole_right + border_width,
                hole_top,
                (right_expander_width - border_width).max(0),
                style.right_top_expander_height.ceil() as i32,
            );
            // Right bottom expander
            subtract_rect(
                &region,
                hole_right + border_width,
                hole_bottom - style.right_bottom_expander_height.ceil() as i32,
                (right_expander_width - border_width).max(0),
                style.right_bottom_expander_height.ceil() as i32,
            );

            // Union back inward revealer notches so frame captures input there.
            // Expand each notch by border_width on sides that touch the hole edge
            // so the border strip is also covered.
            let (top_revealer_width, top_revealer_height) = style.top_revealer_size;
            let (bottom_revealer_width, bottom_revealer_height) = style.bottom_revealer_size;
            let (top_left_revealer_width, top_left_revealer_height) = style.top_left_revealer_size;
            let (top_right_revealer_width, top_right_revealer_height) =
                style.top_right_revealer_size;
            let (bottom_left_revealer_width, bottom_left_revealer_height) =
                style.bottom_left_revealer_size;
            let (bottom_right_revealer_width, bottom_right_revealer_height) =
                style.bottom_right_revealer_size;

            let center = center_menu_x(style, hole_x, hole_width);

            // Center top revealer: touches top hole edge, expand upward
            union_inward_notch(
                &region,
                center - top_revealer_width / 2.0,
                hole_y - border_width_f,
                top_revealer_width,
                top_revealer_height + border_width_f,
            );

            // Center bottom revealer: touches bottom hole edge, expand downward
            union_inward_notch(
                &region,
                center - bottom_revealer_width / 2.0,
                hole_y + hole_height - bottom_revealer_height,
                bottom_revealer_width,
                bottom_revealer_height + border_width_f,
            );

            // Top-left corner revealer: touches top and left hole edges
            union_inward_notch(
                &region,
                hole_x - border_width_f,
                hole_y - border_width_f,
                top_left_revealer_width + border_width_f,
                top_left_revealer_height + border_width_f,
            );

            // Top-right corner revealer: touches top and right hole edges
            union_inward_notch(
                &region,
                hole_x + hole_width - top_right_revealer_width,
                hole_y - border_width_f,
                top_right_revealer_width + border_width_f,
                top_right_revealer_height + border_width_f,
            );

            // Bottom-left corner revealer: touches bottom and left hole edges
            union_inward_notch(
                &region,
                hole_x - border_width_f,
                hole_y + hole_height - bottom_left_revealer_height,
                bottom_left_revealer_width + border_width_f,
                bottom_left_revealer_height + border_width_f,
            );

            // Bottom-right corner revealer: touches bottom and right hole edges
            union_inward_notch(
                &region,
                hole_x + hole_width - bottom_right_revealer_width,
                hole_y + hole_height - bottom_right_revealer_height,
                bottom_right_revealer_width + border_width_f,
                bottom_right_revealer_height + border_width_f,
            );

            surface.set_input_region(Some(&region));
        }
    }

    fn subtract_rect(region: &Region, x: i32, y: i32, width: i32, height: i32) {
        if width > 0 && height > 0 {
            let _ = region.subtract_rectangle(&RectangleInt::new(x, y, width, height));
        }
    }

    fn union_inward_notch(region: &Region, x: f64, y: f64, width: f64, height: f64) {
        if width > 0.0 && height > 0.0 {
            let _ = region.union_rectangle(&RectangleInt::new(
                x.floor() as i32,
                y.floor() as i32,
                width.ceil() as i32,
                height.ceil() as i32,
            ));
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

    const HOLE: (f64, f64, f64, f64) = (500.0, 40.0, 1000.0, 900.0);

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
        let (x, y, w, h) = HOLE;
        let style = FrameStyle {
            top_revealer_size: (400.0, 60.0),
            bottom_right_revealer_size: (300.0, 200.0),
            ..Default::default()
        };
        let polygons = build_hole_polygons(&style, x, y, w, h);

        // The 700px left of the bottom right menu span 500..1200.
        assert!(polygons[0].contains(&(650.0, y + 60.0)));
        assert!(polygons[0].contains(&(1050.0, y + 60.0)));
    }

    /// For every mix of corner menu and expander sizes, the outline must stay
    /// axis-aligned (no diagonals), have no repeated points, and enclose exactly
    /// the hole plus the expanders minus the menus.
    #[test]
    fn hole_is_rectilinear_for_all_menu_combinations() {
        let (x, y, w, h) = HOLE;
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
                                ..Default::default()
                            };
                            let polygons = build_hole_polygons(&style, x, y, w, h);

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
                            let expected =
                                w * h - menus - 2.0 * 6000.0 + (left + right) * (top + bottom);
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
}
