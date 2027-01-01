use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use relm4::gtk::{self, prelude::*};

/// How soon after the list closes a press counts as the one that closed it.
const SAME_PRESS: Duration = Duration::from_millis(100);

/// Makes a click on an open dropdown close it, for dropdowns in layer shell
/// windows.
///
/// The compositor may not see a layer surface as the parent of its popups. It
/// then closes the list when the dropdown is pressed and still passes the
/// press on, which would open the list again. This drops that press.
pub fn close_on_click(dropdown: &gtk::DropDown) {
    let mut child = dropdown.first_child();
    let popover = loop {
        let Some(widget) = child else {
            return;
        };
        child = widget.next_sibling();
        if let Ok(popover) = widget.downcast::<gtk::Popover>() {
            break popover;
        }
    };

    let closed_at = Rc::new(Cell::new(None::<Instant>));
    popover.connect_closed({
        let closed_at = closed_at.clone();
        move |_| closed_at.set(Some(Instant::now()))
    });

    // Runs before the dropdown's own button sees the press.
    let click = gtk::GestureClick::new();
    click.set_propagation_phase(gtk::PropagationPhase::Capture);
    click.connect_pressed(move |click, _, _, _| {
        if closed_at.take().is_some_and(|at| at.elapsed() < SAME_PRESS) {
            click.set_state(gtk::EventSequenceState::Claimed);
        }
    });
    dropdown.add_controller(click);
}
