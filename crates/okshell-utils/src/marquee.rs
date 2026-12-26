use relm4::gtk::{self, glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// Scroll speed, in pixels per second.
const SPEED: f64 = 40.0;
/// How long new text holds still at the start before it starts moving, so the
/// beginning can be read.
const START_PAUSE: Duration = Duration::from_millis(1500);
/// Space between the end of the text and its next start, in pixels.
const GAP: i32 = 48;

#[derive(Clone, Copy)]
enum Phase {
    /// Jump back to the start and pause on the next frame.
    Restart,
    /// Holding still until this frame time (microseconds).
    Paused(i64),
    /// Moving; the frame time of the last step.
    Scrolling(i64),
}

/// A one-line label that scrolls in a continuous loop when it doesn't fit,
/// with a gap between the end of the text and its next start. Text that fits
/// is left alone and centered.
///
/// It works by showing a second copy of the text after the gap and scrolling
/// until the copy is exactly where the original started, then jumping back,
/// which looks the same. It only animates while the text overflows and the
/// widget is on screen.
///
/// Size and placement are up to the caller, through [`widget`](Self::widget).
pub struct Marquee {
    inner: Rc<Inner>,
}

struct Inner {
    scroller: gtk::ScrolledWindow,
    label: gtk::Label,
    copy: gtk::Label,
    phase: Cell<Phase>,
    tick: RefCell<Option<gtk::TickCallbackId>>,
    /// Pending overflow check, and how many frames until it runs.
    check: RefCell<Option<gtk::TickCallbackId>>,
    check_frames: Cell<u32>,
}

impl std::fmt::Debug for Marquee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Marquee")
            .field("text", &self.inner.label.label())
            .finish_non_exhaustive()
    }
}

impl Marquee {
    pub fn new(css_class: &str) -> Self {
        let label = new_label(css_class);
        // Only there for the loop; screen readers get the text once.
        let copy = new_label(css_class);
        copy.set_accessible_role(gtk::AccessibleRole::Presentation);
        copy.set_visible(false);

        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(GAP)
            .halign(gtk::Align::Center)
            .build();
        content.append(&label);
        content.append(&copy);

        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .overflow(gtk::Overflow::Hidden)
            .child(&content)
            .build();

        let inner = Rc::new(Inner {
            scroller,
            label,
            copy,
            phase: Cell::new(Phase::Restart),
            tick: RefCell::new(None),
            check: RefCell::new(None),
            check_frames: Cell::new(0),
        });

        // The adjustment's bounds change whenever the scroller or its content
        // is resized, which is when the text can start or stop fitting. That
        // happens in the middle of layout, where showing or hiding the copy
        // would lose the relayout it needs and leave the text misplaced, so
        // wait for the next frame.
        let weak = Rc::downgrade(&inner);
        inner.scroller.hadjustment().connect_changed(move |_| {
            if let Some(inner) = weak.upgrade() {
                inner.queue_check(1);
            }
        });

        Self { inner }
    }

    /// The widget to put in the layout.
    pub fn widget(&self) -> &gtk::ScrolledWindow {
        &self.inner.scroller
    }

    pub fn text(&self) -> glib::GString {
        self.inner.label.label()
    }

    /// Shows new text from the start, with the start pause. Setting the same
    /// text again changes nothing.
    pub fn set_text(&self, text: &str) {
        let inner = &self.inner;
        if inner.label.label() == text {
            return;
        }
        inner.label.set_label(text);
        inner.copy.set_label(text);
        // The scroller still has the old text's width, so whether the new text
        // fits isn't known until it has been laid out by itself. Ticks run
        // before layout, so that is the second one from now.
        inner.reset(false);
        inner.queue_check(2);
    }
}

impl Drop for Marquee {
    fn drop(&mut self) {
        self.inner.stop();
        if let Some(id) = self.inner.check.take() {
            id.remove();
        }
    }
}

impl Inner {
    fn text_width(&self) -> i32 {
        self.label.measure(gtk::Orientation::Horizontal, -1).1
    }

    /// Runs [`update_overflow`](Self::update_overflow) at the start of a later
    /// frame, outside of layout. A check that is already pending is only ever
    /// pushed back.
    fn queue_check(self: &Rc<Self>, frames: u32) {
        self.check_frames.set(self.check_frames.get().max(frames));
        if self.check.borrow().is_some() {
            return;
        }
        let weak = Rc::downgrade(self);
        let id = self.scroller.add_tick_callback(move |_, _| {
            let Some(inner) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let left = inner.check_frames.get().saturating_sub(1);
            inner.check_frames.set(left);
            if left > 0 {
                return glib::ControlFlow::Continue;
            }
            // Breaking removes the callback, so only forget its id.
            inner.check.take();
            inner.update_overflow();
            glib::ControlFlow::Break
        });
        self.check.replace(Some(id));
    }

    /// Starts or stops the loop to match whether the text fits. Showing the
    /// copy widens the content but not the scroller, so this settles at once.
    fn update_overflow(self: &Rc<Self>) {
        let page = self.scroller.hadjustment().page_size();
        let overflowing = page > 0.0 && f64::from(self.text_width()) > page;
        if overflowing != self.copy.get_visible() {
            self.reset(overflowing);
        }
    }

    /// Goes back to the start of the text, looping or holding still.
    fn reset(self: &Rc<Self>, overflowing: bool) {
        self.copy.set_visible(overflowing);
        self.phase.set(Phase::Restart);
        self.scroller.hadjustment().set_value(0.0);
        if overflowing {
            self.start();
        } else {
            self.stop();
        }
    }

    fn start(self: &Rc<Self>) {
        if self.tick.borrow().is_some() {
            return;
        }
        let weak = Rc::downgrade(self);
        let id = self.scroller.add_tick_callback(move |_, clock| {
            if let Some(inner) = weak.upgrade() {
                inner.step(clock.frame_time());
            }
            glib::ControlFlow::Continue
        });
        self.tick.replace(Some(id));
    }

    fn stop(&self) {
        if let Some(id) = self.tick.take() {
            id.remove();
        }
    }

    fn step(&self, now: i64) {
        let adj = self.scroller.hadjustment();
        match self.phase.get() {
            Phase::Restart => {
                adj.set_value(0.0);
                self.phase
                    .set(Phase::Paused(now + START_PAUSE.as_micros() as i64));
            }
            Phase::Paused(until) => {
                if now >= until {
                    self.phase.set(Phase::Scrolling(now));
                }
            }
            Phase::Scrolling(last) => {
                // Capped so a long gap between frames (e.g. after being off
                // screen) doesn't jump far ahead.
                let elapsed = ((now - last).max(0) as f64 / 1_000_000.0).min(0.1);
                // One loop: the copy has moved to where the original started.
                let period = f64::from(self.text_width() + GAP);
                let mut value = adj.value() + elapsed * SPEED;
                if value >= period {
                    value -= period;
                }
                adj.set_value(value);
                self.phase.set(Phase::Scrolling(now));
            }
        }
    }
}

fn new_label(css_class: &str) -> gtk::Label {
    gtk::Label::builder()
        .css_classes([css_class])
        .single_line_mode(true)
        .wrap(false)
        .xalign(0.5)
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_for(ms: u64) {
        let main_loop = glib::MainLoop::new(None, false);
        let quit = main_loop.clone();
        glib::timeout_add_local_once(Duration::from_millis(ms), move || quit.quit());
        main_loop.run();
    }

    /// Text that fits must be fully in view, whatever was shown before it.
    #[test]
    #[ignore = "needs a display"]
    fn fitting_text_is_in_view_after_scrolling_text() {
        gtk::init().unwrap();
        let marquee = Marquee::new("test");
        let scroller = marquee.widget();
        scroller.set_propagate_natural_width(true);
        scroller.set_propagate_natural_height(true);
        scroller.set_max_content_width(200);
        scroller.set_halign(gtk::Align::Center);
        let window = gtk::Window::builder()
            .default_width(400)
            .child(scroller)
            .build();
        window.present();
        run_for(300);

        let long = "A long track title that will never fit in the bar";
        for steps in [&["A medium title"][..], &["mpv", "A medium title"][..]] {
            marquee.set_text(long);
            run_for(2500);
            assert!(marquee.inner.copy.get_visible());
            assert!(scroller.hadjustment().value() > 0.0);

            for text in steps {
                marquee.set_text(text);
                run_for(300);
            }
            let label = &marquee.inner.label;
            let bounds = label.compute_bounds(scroller).unwrap();
            assert!(!marquee.inner.copy.get_visible());
            assert!(
                bounds.x() >= 0.0 && bounds.x() + bounds.width() <= scroller.width() as f32,
                "{steps:?}: label at {bounds:?} in a width of {}",
                scroller.width()
            );
        }
    }
}
