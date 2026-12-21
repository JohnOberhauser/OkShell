use relm4::gtk::{self, glib, prelude::*};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

const TICK: Duration = Duration::from_millis(30);
/// Ticks to hold still at each end before moving on.
const PAUSE_TICKS: u32 = 40;
/// Pixels moved per tick while scrolling.
const STEP: f64 = 2.0;

#[derive(Clone, Copy)]
enum ScrollState {
    PauseStart(u32),
    Scrolling,
    PauseEnd(u32),
}

/// Scrolls the content of `scrolled_window` back and forth horizontally when
/// it doesn't fit: pause, scroll to the end, pause, jump back to the start.
/// Content that fits is left alone.
///
/// Remove the returned source when the widget is dropped. When the content
/// changes, set the horizontal adjustment back to 0 so it starts over.
pub fn start_marquee(scrolled_window: &gtk::ScrolledWindow) -> glib::SourceId {
    let state = Rc::new(Cell::new(ScrollState::PauseStart(0)));
    let scroll = scrolled_window.clone();
    glib::timeout_add_local(TICK, move || {
        let adj = scroll.hadjustment();
        let max = adj.upper() - adj.page_size();
        if max <= 0.0 {
            return glib::ControlFlow::Continue;
        }
        match state.get() {
            ScrollState::PauseStart(n) => {
                if n >= PAUSE_TICKS {
                    state.set(ScrollState::Scrolling);
                } else {
                    state.set(ScrollState::PauseStart(n + 1));
                }
            }
            ScrollState::Scrolling => {
                let current = adj.value();
                if current >= max {
                    state.set(ScrollState::PauseEnd(0));
                } else {
                    adj.set_value(current + STEP);
                }
            }
            ScrollState::PauseEnd(n) => {
                if n >= PAUSE_TICKS {
                    adj.set_value(0.0);
                    state.set(ScrollState::PauseStart(0));
                } else {
                    state.set(ScrollState::PauseEnd(n + 1));
                }
            }
        }
        glib::ControlFlow::Continue
    })
}
