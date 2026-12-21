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
        });

        // The adjustment's bounds change whenever the scroller or its content
        // is resized, which is when the text can start or stop fitting.
        let weak = Rc::downgrade(&inner);
        inner.scroller.hadjustment().connect_changed(move |_| {
            if let Some(inner) = weak.upgrade() {
                inner.update_overflow();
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
        inner.phase.set(Phase::Restart);
        inner.scroller.hadjustment().set_value(0.0);
        inner.update_overflow();
    }
}

impl Drop for Marquee {
    fn drop(&mut self) {
        self.inner.stop();
    }
}

impl Inner {
    fn text_width(&self) -> i32 {
        self.label.measure(gtk::Orientation::Horizontal, -1).1
    }

    /// Starts or stops the loop to match whether the text fits. Showing the
    /// copy widens the content but not the scroller, so this settles at once.
    fn update_overflow(self: &Rc<Self>) {
        let page = self.scroller.hadjustment().page_size();
        let overflowing = page > 0.0 && f64::from(self.text_width()) > page;
        if overflowing == self.copy.is_visible() {
            return;
        }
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
