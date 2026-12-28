use relm4::gtk::{self, prelude::*};
use std::cell::Cell;
use std::rc::Rc;

/// Slides a bar widget in and out through the revealer at its root.
///
/// It slides along the bar, so the section around it shrinks and grows with it.
/// Once closed, the revealer is hidden completely (`visible` is false), because a
/// section with only hidden widgets hides too.
#[derive(Debug)]
pub(crate) struct SlideToggle {
    revealer: gtk::Revealer,
    /// Whether it should be showing. Read when the revealer gets mapped.
    shown: Rc<Cell<bool>>,
}

impl SlideToggle {
    /// Takes over the revealer, which starts out hidden.
    pub(crate) fn new(revealer: &gtk::Revealer, bar_orientation: gtk::Orientation) -> Self {
        revealer.set_transition_type(match bar_orientation {
            gtk::Orientation::Vertical => gtk::RevealerTransitionType::SlideDown,
            _ => gtk::RevealerTransitionType::SlideRight,
        });
        revealer.set_reveal_child(false);
        revealer.set_visible(false);

        // A revealer only animates while it's mapped, so opening it has to wait for that.
        let shown = Rc::new(Cell::new(false));
        let shown_clone = shown.clone();
        revealer.connect_map(move |revealer| revealer.set_reveal_child(shown_clone.get()));
        revealer.connect_child_revealed_notify(hide_if_closed);

        Self {
            revealer: revealer.clone(),
            shown,
        }
    }

    pub(crate) fn set_shown(&self, show: bool) {
        if self.shown.replace(show) == show {
            return;
        }
        if show {
            self.revealer.set_visible(true);
            // Otherwise the map handler does this.
            if self.revealer.is_mapped() {
                self.revealer.set_reveal_child(true);
            }
        } else {
            self.revealer.set_reveal_child(false);
            // It may have closed right away, or never have opened.
            hide_if_closed(&self.revealer);
        }
    }
}

/// Hides the revealer if it's closed and not opening.
fn hide_if_closed(revealer: &gtk::Revealer) {
    if !revealer.reveals_child() && !revealer.is_child_revealed() {
        revealer.set_visible(false);
    }
}
