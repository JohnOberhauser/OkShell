//! A replacement for `gtk::Revealer` / `DiagonalRevealer` + `gtk::Stack` for frame menus.
//!
//! - Reveals/hides with a configurable style, ease and ease type (including overshooting curves
//!   like back/elastic/spring, which GtkRevealer can't do).
//! - Holds named children like a `gtk::Stack`, crossfades between them, and animates its
//!   own size from the old child's size to the new one.
//!
//! The API mirrors the bits of `gtk::Stack` that `Frame` uses (`add_named`, `child_by_name`,
//! `visible_child_name`, `set_visible_child_name`, `remove_all`).

use okshell_config::schema::menus::{Ease, EaseType, MenuAnimation, MenuAnimationStyle};
use relm4::gtk::{self, glib, graphene, gsk, prelude::*, subclass::prelude::*};
use std::cell::RefCell;

/// Which edge/corner of the menu is attached to the bars, i.e. where it grows out of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RevealOrigin {
    Top,
    Bottom,
    #[default]
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Anchor {
    /// Axis isn't revealed; content centered.
    None,
    /// Grows from the start edge (left/top) toward the end.
    Start,
    /// Grows from the end edge (right/bottom) toward the start.
    End,
}

impl RevealOrigin {
    fn horizontal(self) -> Anchor {
        match self {
            RevealOrigin::Left | RevealOrigin::TopLeft | RevealOrigin::BottomLeft => Anchor::Start,
            RevealOrigin::Right | RevealOrigin::TopRight | RevealOrigin::BottomRight => Anchor::End,
            RevealOrigin::Top | RevealOrigin::Bottom => Anchor::None,
        }
    }

    fn vertical(self) -> Anchor {
        match self {
            RevealOrigin::Top | RevealOrigin::TopLeft | RevealOrigin::TopRight => Anchor::Start,
            RevealOrigin::Bottom | RevealOrigin::BottomLeft | RevealOrigin::BottomRight => {
                Anchor::End
            }
            RevealOrigin::Left | RevealOrigin::Right => Anchor::None,
        }
    }
}

/// Everything needed to evaluate an easing curve.
#[derive(Debug, Clone, Copy)]
struct Curve {
    ease: Ease,
    ease_type: EaseType,
    strength: f64,
}

impl Curve {
    const LINEAR: Curve = Curve {
        ease: Ease::Out,
        ease_type: EaseType::Linear,
        strength: 1.0,
    };

    fn new(ease: Ease, ease_type: EaseType, config: &MenuAnimation) -> Self {
        Self {
            ease,
            ease_type,
            strength: config.overshoot_factor(),
        }
    }

    fn apply(self, t: f64) -> f64 {
        self.ease_type.apply(self.ease, t, self.strength)
    }
}

/// A value animating from `from` to `to`. The start time is latched on the first frame-clock
/// tick after creation, so a stale clock time never causes a jump.
#[derive(Debug, Clone, Copy)]
struct Tween {
    from: f64,
    to: f64,
    start_us: Option<i64>,
    duration_us: i64,
    curve: Curve,
}

impl Tween {
    fn fixed(value: f64) -> Self {
        Self {
            from: value,
            to: value,
            start_us: Some(0),
            duration_us: 0,
            curve: Curve::LINEAR,
        }
    }

    fn animate(from: f64, to: f64, duration_ms: u32, curve: Curve) -> Self {
        if duration_ms == 0 || (from - to).abs() < f64::EPSILON {
            return Self::fixed(to);
        }
        Self {
            from,
            to,
            start_us: None,
            duration_us: duration_ms as i64 * 1000,
            curve,
        }
    }

    fn begin(&mut self, now: i64) {
        if self.start_us.is_none() {
            self.start_us = Some(now);
        }
    }

    fn progress(&self, now: i64) -> f64 {
        match self.start_us {
            None => 0.0,
            Some(_) if self.duration_us <= 0 => 1.0,
            Some(start) => ((now - start) as f64 / self.duration_us as f64).clamp(0.0, 1.0),
        }
    }

    fn is_done(&self, now: i64) -> bool {
        self.progress(now) >= 1.0
    }

    fn value(&self, now: i64) -> f64 {
        let p = self.progress(now);
        if p >= 1.0 {
            self.to
        } else {
            self.from + (self.to - self.from) * self.curve.apply(p)
        }
    }
}

struct Page {
    name: String,
    widget: gtk::Widget,
}

pub struct State {
    pages: Vec<Page>,
    current: Option<gtk::Widget>,
    previous: Option<gtk::Widget>,
    origin: RevealOrigin,
    /// Where content sits on an axis the menu doesn't reveal along (e.g. vertical for left/right menus).
    cross_align: gtk::Align,
    config: MenuAnimation,
    revealed: bool,
    reveal: Tween,
    width: Tween,
    height: Tween,
    crossfade: Tween,
    child_min_width: i32,
    child_min_height: i32,
    /// The current child's natural size, unanimated.
    natural_width: i32,
    natural_height: i32,
    /// How much space the parent actually has for us, learned when it gives us less than our
    /// natural size at rest (e.g. a menu taller than the screen). Size animations run between
    /// visible sizes so a 1500px menu on a 1000px screen doesn't animate (and overshoot) over
    /// 500px nobody can see.
    available_width: Option<i32>,
    available_height: Option<i32>,
    /// Set by a child switch so the resize animates even if `animate_content_resize` is off.
    switch_pending: bool,
    now: i64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pages: Vec::new(),
            current: None,
            previous: None,
            origin: RevealOrigin::default(),
            cross_align: gtk::Align::Center,
            config: MenuAnimation::default(),
            revealed: false,
            reveal: Tween::fixed(0.0),
            width: Tween::fixed(0.0),
            height: Tween::fixed(0.0),
            crossfade: Tween::fixed(1.0),
            child_min_width: 0,
            child_min_height: 0,
            natural_width: 0,
            natural_height: 0,
            available_width: None,
            available_height: None,
            switch_pending: false,
            now: 0,
        }
    }
}

impl State {
    fn tweens(&self) -> [Tween; 4] {
        [self.reveal, self.width, self.height, self.crossfade]
    }

    /// The size along one axis before the reveal factor: the animated value while a resize is
    /// running, otherwise the real natural size (so the parent can tell us what fits).
    fn full_size(&self, orientation: gtk::Orientation) -> f64 {
        let (tween, natural) = match orientation {
            gtk::Orientation::Horizontal => (&self.width, self.natural_width),
            _ => (&self.height, self.natural_height),
        };
        if tween.is_done(self.now) {
            natural as f64
        } else {
            tween.value(self.now).max(0.0)
        }
    }

    /// Learned available space, or `fallback` (the window size) before anything is learned.
    fn available(&self, orientation: gtk::Orientation, fallback: f64) -> f64 {
        let available = match orientation {
            gtk::Orientation::Horizontal => self.available_width,
            _ => self.available_height,
        };
        available.map_or(fallback, |a| a as f64)
    }

    fn fully_hidden(&self) -> bool {
        !self.revealed && self.reveal.is_done(self.now)
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct MenuStack {
        pub(super) state: RefCell<State>,
        pub(super) tick_id: RefCell<Option<gtk::TickCallbackId>>,
        /// Background card drawn behind the pages at the stack's animated size. Only styled
        /// when the frame is hidden (menus float as cards). Drawing it here instead of on each
        /// menu keeps it opaque while menus crossfade, and makes it follow resize animations.
        pub(super) card: RefCell<Option<gtk::Widget>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MenuStack {
        const NAME: &'static str = "OkShellMenuStack";
        type Type = super::MenuStack;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("menu-stack");
        }
    }

    impl ObjectImpl for MenuStack {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.set_overflow(gtk::Overflow::Hidden);
            let card = gtk::Box::builder().css_classes(["menu-card"]).build();
            card.set_parent(&*obj);
            self.card.replace(Some(card.upcast()));
        }

        fn dispose(&self) {
            if let Some(id) = self.tick_id.take() {
                id.remove();
            }
            if let Some(card) = self.card.take() {
                card.unparent();
            }
            let pages = {
                let mut s = self.state.borrow_mut();
                s.current = None;
                s.previous = None;
                std::mem::take(&mut s.pages)
            };
            for page in pages {
                page.widget.unparent();
            }
        }
    }

    impl WidgetImpl for MenuStack {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::ConstantSize
        }

        fn compute_expand(&self, hexpand: &mut bool, vexpand: &mut bool) {
            let s = self.state.borrow();
            *hexpand = s
                .pages
                .iter()
                .any(|page| page.widget.compute_expand(gtk::Orientation::Horizontal));
            // Only the current menu, so one with an expanding list doesn't stretch the others.
            *vexpand = s
                .current
                .as_ref()
                .is_some_and(|menu| menu.compute_expand(gtk::Orientation::Vertical));
        }

        fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            self.obj().measure_animated(orientation)
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            self.obj().allocate_children(width, height);
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            self.obj().snapshot_children(snapshot);
        }

        fn unmap(&self) {
            self.parent_unmap();
            self.obj().finish_animations();
        }
    }
}

glib::wrapper! {
    pub struct MenuStack(ObjectSubclass<imp::MenuStack>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for MenuStack {
    fn default() -> Self {
        Self::new(RevealOrigin::default())
    }
}

impl MenuStack {
    pub fn new(origin: RevealOrigin) -> Self {
        let obj: Self = glib::Object::new();
        obj.imp().state.borrow_mut().origin = origin;
        obj.add_css_class(match origin {
            RevealOrigin::Top => "origin-top",
            RevealOrigin::Bottom => "origin-bottom",
            RevealOrigin::Left => "origin-left",
            RevealOrigin::Right => "origin-right",
            RevealOrigin::TopLeft => "origin-top-left",
            RevealOrigin::TopRight => "origin-top-right",
            RevealOrigin::BottomLeft => "origin-bottom-left",
            RevealOrigin::BottomRight => "origin-bottom-right",
        });
        obj
    }

    // ---------------------------------------------------------------- public API

    pub fn set_origin(&self, origin: RevealOrigin) {
        let changed = {
            let mut s = self.imp().state.borrow_mut();
            let changed = s.origin != origin;
            s.origin = origin;
            changed
        };
        if changed {
            self.queue_resize();
        }
    }

    /// Where content sits along the axis the menu doesn't reveal on. Should match the side the
    /// menu grows toward so a resize overshoot doesn't shift the content. Cheap to `#[watch]`.
    pub fn set_cross_align(&self, align: gtk::Align) {
        let changed = {
            let mut s = self.imp().state.borrow_mut();
            let changed = s.cross_align != align;
            s.cross_align = align;
            changed
        };
        if changed {
            self.queue_allocate();
        }
    }

    /// Overrides whether the stack expands vertically. `None` restores the default, which is to
    /// expand if the current menu does. When spacers around the stack decide
    /// where the extra space goes (expand up/down/both ways), pass `Some(false)` so the stack
    /// doesn't take a share of it and show it as empty space under shorter menus.
    /// Cheap to `#[watch]`.
    pub fn set_vexpand_override(&self, expand: Option<bool>) {
        match expand {
            Some(expand) => {
                if !self.is_vexpand_set() || self.vexpands() != expand {
                    self.set_vexpand(expand);
                }
            }
            None => {
                if self.is_vexpand_set() {
                    self.set_vexpand_set(false);
                }
            }
        }
    }

    /// GTK caches whether a widget expands, and doesn't know that ours depends on the current
    /// menu. Changing `vexpand-set` is the only public way to clear that cache.
    fn recompute_expand(&self) {
        if !self.is_vexpand_set() {
            self.set_vexpand_set(true);
            self.set_vexpand_set(false);
        }
    }

    /// Cheap to call every update (`#[watch]`), only stores the config when it changed.
    /// Applies to the next animation that starts.
    pub fn set_animation(&self, animation: MenuAnimation) {
        let mut s = self.imp().state.borrow_mut();
        if s.config != animation {
            s.config = animation;
        }
    }

    pub fn is_revealed(&self) -> bool {
        self.imp().state.borrow().revealed
    }

    /// Cheap to call every update (`#[watch]`), no-op when unchanged.
    pub fn set_revealed(&self, revealed: bool) {
        let mapped = WidgetExt::is_mapped(self);
        {
            let mut s = self.imp().state.borrow_mut();
            if s.revealed == revealed {
                return;
            }
            s.revealed = revealed;
            let now = s.now;
            let target = if revealed { 1.0 } else { 0.0 };
            s.reveal = if mapped {
                let (duration, curve) = if revealed {
                    (
                        s.config.open_duration_ms,
                        Curve::new(s.config.open_ease, s.config.open_ease_type, &s.config),
                    )
                } else {
                    (
                        s.config.close_duration_ms,
                        Curve::new(s.config.close_ease, s.config.close_ease_type, &s.config),
                    )
                };
                Tween::animate(s.reveal.value(now), target, duration, curve)
            } else {
                Tween::fixed(target)
            };
        }
        self.update_child_visibility();
        self.ensure_ticking();
        self.queue_resize();
    }

    pub fn add_named(&self, child: &impl IsA<gtk::Widget>, name: Option<&str>) {
        let widget: gtk::Widget = child.as_ref().clone();
        if widget.parent().is_some() {
            tracing::warn!("MenuStack::add_named: child already has a parent, unparenting it");
            widget.unparent();
        }
        widget.set_child_visible(false);
        widget.set_parent(self);
        {
            let mut s = self.imp().state.borrow_mut();
            s.pages.push(Page {
                name: name.unwrap_or_default().to_owned(),
                widget: widget.clone(),
            });
            if s.current.is_none() {
                s.current = Some(widget);
            }
        }
        self.update_child_visibility();
        self.queue_resize();
    }

    pub fn child_by_name(&self, name: &str) -> Option<gtk::Widget> {
        self.imp()
            .state
            .borrow()
            .pages
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.widget.clone())
    }

    pub fn visible_child_name(&self) -> Option<String> {
        let s = self.imp().state.borrow();
        let current = s.current.as_ref()?;
        s.pages
            .iter()
            .find(|p| &p.widget == current)
            .map(|p| p.name.clone())
    }

    pub fn set_visible_child_name(&self, name: &str) {
        let Some(widget) = self.child_by_name(name) else {
            return;
        };
        let mapped = WidgetExt::is_mapped(self);
        {
            let mut s = self.imp().state.borrow_mut();
            if s.current.as_ref() == Some(&widget) {
                return;
            }
            let now = s.now;
            let on_screen = mapped && s.reveal.value(now) > 0.001;
            if on_screen && s.config.crossfade_duration_ms > 0 {
                s.previous = s.current.take();
                s.crossfade = Tween::animate(
                    0.0,
                    1.0,
                    s.config.crossfade_duration_ms,
                    Curve {
                        ease: Ease::InOut,
                        ease_type: EaseType::Cubic,
                        strength: 1.0,
                    },
                );
            } else {
                s.previous = None;
                s.crossfade = Tween::fixed(1.0);
            }
            s.current = Some(widget);
            s.switch_pending = on_screen;
        }
        self.recompute_expand();
        self.update_child_visibility();
        self.ensure_ticking();
        self.queue_resize();
    }

    pub fn remove_all(&self) {
        let pages = {
            let mut s = self.imp().state.borrow_mut();
            s.current = None;
            s.previous = None;
            s.crossfade = Tween::fixed(1.0);
            s.switch_pending = false;
            std::mem::take(&mut s.pages)
        };
        for page in pages {
            page.widget.unparent();
        }
        self.queue_resize();
    }

    // ---------------------------------------------------------------- animation plumbing

    fn ensure_ticking(&self) {
        if self.imp().tick_id.borrow().is_some() {
            return;
        }
        let animating = {
            let s = self.imp().state.borrow();
            s.tweens().iter().any(|t| !t.is_done(s.now))
        };
        if !animating {
            return;
        }
        let id = self.add_tick_callback(|stack, clock| {
            if stack.on_tick(clock.frame_time()) {
                stack.imp().tick_id.replace(None);
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
        self.imp().tick_id.replace(Some(id));
    }

    /// Returns true when every animation has finished.
    fn on_tick(&self, now: i64) -> bool {
        let done = {
            let mut s = self.imp().state.borrow_mut();
            s.now = now;
            s.reveal.begin(now);
            s.width.begin(now);
            s.height.begin(now);
            s.crossfade.begin(now);
            if s.crossfade.is_done(now) {
                s.previous = None;
            }
            let done = s.tweens().iter().all(|t| t.is_done(now));
            if done {
                s.switch_pending = false;
            }
            done
        };
        self.update_child_visibility();
        self.queue_resize();
        done
    }

    fn finish_animations(&self) {
        {
            let mut s = self.imp().state.borrow_mut();
            s.reveal = Tween::fixed(s.reveal.to);
            s.width = Tween::fixed(s.width.to);
            s.height = Tween::fixed(s.height.to);
            s.crossfade = Tween::fixed(1.0);
            s.previous = None;
            s.switch_pending = false;
        }
        self.update_child_visibility();
    }

    fn update_child_visibility(&self) {
        let changes: Vec<(gtk::Widget, bool)> = {
            let s = self.imp().state.borrow();
            let now = s.now;
            let shown = s.revealed || !s.reveal.is_done(now);
            let fading = !s.crossfade.is_done(now);
            s.pages
                .iter()
                .map(|p| {
                    let is_current = s.current.as_ref() == Some(&p.widget);
                    let is_previous = fading && s.previous.as_ref() == Some(&p.widget);
                    (p.widget.clone(), shown && (is_current || is_previous))
                })
                .collect()
        };
        for (widget, visible) in changes {
            if widget.is_child_visible() != visible {
                widget.set_child_visible(visible);
            }
        }
    }

    /// Measures the current child and retargets the size tweens if its natural size changed.
    fn sync_size_target(&self) {
        let current = self.imp().state.borrow().current.clone();
        let (min_w, nat_w, min_h, nat_h) = match &current {
            Some(child) if child.is_visible() => {
                let (min_w, nat_w, _, _) = child.measure(gtk::Orientation::Horizontal, -1);
                let (min_h, nat_h, _, _) = child.measure(gtk::Orientation::Vertical, nat_w);
                (min_w, nat_w, min_h, nat_h)
            }
            _ => (0, 0, 0, 0),
        };
        let mapped = WidgetExt::is_mapped(self);
        let window_w = self.window_size(gtk::Orientation::Horizontal);
        let window_h = self.window_size(gtk::Orientation::Vertical);

        let changed = {
            let mut guard = self.imp().state.borrow_mut();
            let s = &mut *guard;
            s.child_min_width = min_w;
            s.child_min_height = min_h;
            s.natural_width = nat_w;
            s.natural_height = nat_h;
            let avail_w = s.available(gtk::Orientation::Horizontal, window_w);
            let avail_h = s.available(gtk::Orientation::Vertical, window_h);
            let now = s.now;
            let on_screen = mapped && s.reveal.value(now) > 0.001;
            let animate = on_screen && (s.config.animate_content_resize || s.switch_pending);
            let duration = s.config.resize_duration_ms;
            let curve = Curve::new(s.config.resize_ease, s.config.resize_ease_type, &s.config);
            let w = retarget(
                &mut s.width,
                nat_w as f64,
                avail_w,
                animate,
                now,
                duration,
                curve,
            );
            let h = retarget(
                &mut s.height,
                nat_h as f64,
                avail_h,
                animate,
                now,
                duration,
                curve,
            );
            w || h
        };

        if changed {
            self.ensure_ticking();
        }
    }

    /// The window size along an axis: an upper bound on the space we can ever get.
    fn window_size(&self, orientation: gtk::Orientation) -> f64 {
        let size = self.root().map_or(0, |root| match orientation {
            gtk::Orientation::Horizontal => WidgetExt::width(root.upcast_ref::<gtk::Widget>()),
            _ => WidgetExt::height(root.upcast_ref::<gtk::Widget>()),
        });
        if size > 0 { size as f64 } else { f64::INFINITY }
    }

    // ---------------------------------------------------------------- layout & drawing

    fn measure_animated(&self, orientation: gtk::Orientation) -> (i32, i32, i32, i32) {
        self.sync_size_target();

        let s = self.imp().state.borrow();
        if s.fully_hidden() {
            return (0, 0, -1, -1);
        }
        let now = s.now;
        let reveal = s.reveal.value(now).max(0.0);
        let (child_min, full, anchor) = match orientation {
            gtk::Orientation::Horizontal => (
                s.child_min_width,
                s.full_size(gtk::Orientation::Horizontal),
                s.origin.horizontal(),
            ),
            _ => (
                s.child_min_height,
                s.full_size(gtk::Orientation::Vertical),
                s.origin.vertical(),
            ),
        };
        let factor = if anchor == Anchor::None { 1.0 } else { reveal };
        let natural = (full.max(0.0) * factor).round() as i32;
        let minimum = if orientation == gtk::Orientation::Horizontal && anchor == Anchor::None {
            // Top/bottom menus keep their full width for the whole reveal. If that were also
            // their minimum, a side menu opening or closing at the same time could push the
            // combined minimum past the screen width, growing the window and the bars with it.
            // Yield instead: we still get the natural width when it fits, and otherwise the
            // content keeps its own minimum and is clipped.
            0
        } else {
            (child_min as f64 * factor.min(1.0)).ceil() as i32
        };
        (minimum.min(natural), natural, -1, -1)
    }

    fn allocate_children(&self, width: i32, height: i32) {
        self.allocate_card(width, height);

        // On axes the menu doesn't reveal along, an expanding stack should hand its whole
        // allocation to the content, also mid-animation, so it doesn't change size at the end.
        let origin_now = self.imp().state.borrow().origin;
        let fill_w = origin_now.horizontal() == Anchor::None
            && WidgetExt::compute_expand(self, gtk::Orientation::Horizontal);
        let fill_h = origin_now.vertical() == Anchor::None
            && WidgetExt::compute_expand(self, gtk::Orientation::Vertical);

        {
            let mut s = self.imp().state.borrow_mut();
            let now = s.now;
            let settled = s.revealed && s.reveal.is_done(now);
            if settled && s.width.is_done(now) {
                s.available_width = learn_available(s.available_width, width, s.natural_width);
            }
            if settled && s.height.is_done(now) {
                s.available_height = learn_available(s.available_height, height, s.natural_height);
            }
        }
        let window_w = self.window_size(gtk::Orientation::Horizontal);
        let window_h = self.window_size(gtk::Orientation::Vertical);

        let (
            children,
            reveal,
            expected_w,
            expected_h,
            avail_w,
            avail_h,
            origin,
            style,
            cross_align,
        ) = {
            let s = self.imp().state.borrow();
            let now = s.now;
            let mut children = Vec::with_capacity(2);
            if let Some(current) = &s.current {
                children.push(current.clone());
            }
            if let Some(previous) = &s.previous
                && !s.crossfade.is_done(now)
            {
                children.push(previous.clone());
            }
            let reveal = s.reveal.value(now);
            let factor = |anchor: Anchor| {
                if anchor == Anchor::None {
                    1.0
                } else {
                    reveal.max(0.0)
                }
            };
            // What measure() asked for this frame (including any overshoot).
            let expected_w =
                (s.full_size(gtk::Orientation::Horizontal) * factor(s.origin.horizontal())).round();
            let expected_h =
                (s.full_size(gtk::Orientation::Vertical) * factor(s.origin.vertical())).round();
            // Content only tracks the moving edge while opening/closing. Once open, a resize
            // should uncover/cover content pinned to the bar instead of sliding it around.
            let style = if s.reveal.is_done(now) && s.config.style.slides() {
                MenuAnimationStyle::Wipe
            } else {
                s.config.style
            };
            (
                children,
                reveal,
                expected_w as i32,
                expected_h as i32,
                s.available(gtk::Orientation::Horizontal, window_w),
                s.available(gtk::Orientation::Vertical, window_h),
                s.origin,
                style,
                s.cross_align,
            )
        };

        for child in children {
            if !child.is_child_visible() || !child.is_visible() {
                continue;
            }

            // Content gets its own resting size so overshooting easings only move the container
            // edge, never the content. See `content_size` for the exceptions.
            let (min_w, nat_w, _, _) = child.measure(gtk::Orientation::Horizontal, -1);
            let child_w = content_size(min_w, nat_w, avail_w, width, expected_w, fill_w);
            let (min_h, nat_h, _, _) = child.measure(gtk::Orientation::Vertical, child_w);
            let child_h = content_size(min_h, nat_h, avail_h, height, expected_h, fill_h);

            let x = position_on_axis(origin.horizontal(), style, cross_align, width, child_w);
            let y = position_on_axis(origin.vertical(), style, cross_align, height, child_h);

            let mut transform = gsk::Transform::new();
            if style == MenuAnimationStyle::Zoom {
                // Capped at 1 so overshoot doesn't make the content itself pulse.
                let scale = reveal.clamp(0.001, 1.0) as f32;
                let pivot = graphene::Point::new(
                    pivot_on_axis(origin.horizontal(), width),
                    pivot_on_axis(origin.vertical(), height),
                );
                let back = graphene::Point::new(-pivot.x(), -pivot.y());
                transform = transform
                    .translate(&pivot)
                    .scale(scale, scale)
                    .translate(&back);
            }
            transform = transform.translate(&graphene::Point::new(x as f32, y as f32));

            child.allocate(child_w, child_h, -1, Some(transform));
        }
    }

    /// The card fills the stack minus the current menu's margins (the floating gaps), so it
    /// lines up with where the menu's own box would be.
    fn allocate_card(&self, width: i32, height: i32) {
        let Some(card) = self.imp().card.borrow().clone() else {
            return;
        };
        let current = self.imp().state.borrow().current.clone();
        let rect = current.filter(|c| c.is_child_visible()).map(|c| {
            let x = c.margin_start();
            let y = c.margin_top();
            (
                x,
                y,
                width - x - c.margin_end(),
                height - y - c.margin_bottom(),
            )
        });
        let fits = rect.is_some_and(|(_, _, w, h)| {
            w > 0
                && h > 0
                && card.measure(gtk::Orientation::Horizontal, -1).0 <= w
                && card.measure(gtk::Orientation::Vertical, w).0 <= h
        });
        if card.is_child_visible() != fits {
            card.set_child_visible(fits);
        }
        if let (true, Some((x, y, w, h))) = (fits, rect) {
            let transform =
                gsk::Transform::new().translate(&graphene::Point::new(x as f32, y as f32));
            card.allocate(w, h, -1, Some(transform));
        }
    }

    fn snapshot_children(&self, snapshot: &gtk::Snapshot) {
        let width = WidgetExt::width(self);
        let height = WidgetExt::height(self);
        if width <= 0 || height <= 0 {
            return;
        }

        if let Some(card) = self.imp().card.borrow().as_ref()
            && card.is_child_visible()
        {
            self.snapshot_child(card, snapshot);
        }

        let (current, previous, reveal, crossfade, fading, style) = {
            let s = self.imp().state.borrow();
            let now = s.now;
            (
                s.current.clone(),
                s.previous.clone(),
                s.reveal.value(now),
                s.crossfade.value(now).clamp(0.0, 1.0),
                !s.crossfade.is_done(now),
                s.config.style,
            )
        };

        let base = if style.fades() {
            reveal.clamp(0.0, 1.0)
        } else {
            1.0
        };

        snapshot.push_clip(&graphene::Rect::new(0.0, 0.0, width as f32, height as f32));
        if fading && let Some(previous) = &previous {
            self.snapshot_with_opacity(previous, snapshot, base * (1.0 - crossfade));
        }
        if let Some(current) = &current {
            let alpha = if fading { base * crossfade } else { base };
            self.snapshot_with_opacity(current, snapshot, alpha);
        }
        snapshot.pop();
    }

    fn snapshot_with_opacity(&self, child: &gtk::Widget, snapshot: &gtk::Snapshot, opacity: f64) {
        if opacity <= 0.0 {
            return;
        }
        if opacity >= 1.0 {
            self.snapshot_child(child, snapshot);
            return;
        }
        snapshot.push_opacity(opacity);
        self.snapshot_child(child, snapshot);
        snapshot.pop();
    }
}

fn retarget(
    tween: &mut Tween,
    natural: f64,
    available: f64,
    animate: bool,
    now: i64,
    duration_ms: u32,
    curve: Curve,
) -> bool {
    let target = natural.min(available);
    if (tween.to - target).abs() < 0.5 {
        return false;
    }
    *tween = if animate {
        let from = tween.value(now).min(available);
        Tween::animate(from, target, duration_ms, curve)
    } else {
        Tween::fixed(target)
    };
    true
}

/// The size to give the content along one axis.
///
/// - `fill`: the stack is expanding on this axis, so the content takes the whole allocation.
/// - The parent gave us less than we asked for (e.g. a menu taller than the screen): the content
///   gets the space that's actually there, so scrolled windows scroll instead of being clipped.
/// - The parent gave us more than we asked for: the content fills it.
/// - Otherwise the content gets its natural size, even while the container overshoots.
///
/// Natural size is capped at the space known to be available, so content that will end up
/// scrolling gets its final size from the first frame of a switch.
fn content_size(
    min: i32,
    natural: i32,
    available: f64,
    allocated: i32,
    expected: i32,
    fill: bool,
) -> i32 {
    let natural = if available.is_finite() {
        natural.min(available as i32)
    } else {
        natural
    };
    let size = if fill {
        allocated
    } else if allocated + 1 < expected {
        natural.min(allocated)
    } else if allocated > expected + 1 {
        natural.max(allocated)
    } else {
        natural
    };
    size.max(min)
}

/// Update what we know about the space the parent has, from an allocation at rest.
fn learn_available(known: Option<i32>, allocated: i32, natural: i32) -> Option<i32> {
    if allocated + 1 < natural {
        // Asked for more than we got: this is exactly the space there is.
        Some(allocated)
    } else if known.is_some_and(|known| allocated > known) {
        // Got more than we thought was there; the space grew, so forget the old limit.
        None
    } else {
        known
    }
}

fn position_on_axis(
    anchor: Anchor,
    style: MenuAnimationStyle,
    cross_align: gtk::Align,
    container: i32,
    child: i32,
) -> i32 {
    match anchor {
        Anchor::None => match cross_align {
            gtk::Align::Start => 0,
            gtk::Align::End => container - child,
            _ => (container - child) / 2,
        },
        // Sliding: the child's far edge follows the growing edge of the container, but stops at
        // its resting position (pinned to the bar edge) once the container is at least as big,
        // so overshoot moves only the container edge.
        // Otherwise: the child stays pinned to the bar edge and gets uncovered.
        Anchor::Start => {
            if style.slides() {
                (container - child).min(0)
            } else {
                0
            }
        }
        Anchor::End => {
            if style.slides() {
                (container - child).max(0)
            } else {
                container - child
            }
        }
    }
}

fn pivot_on_axis(anchor: Anchor, container: i32) -> f32 {
    match anchor {
        Anchor::None => container as f32 / 2.0,
        Anchor::Start => 0.0,
        Anchor::End => container as f32,
    }
}
