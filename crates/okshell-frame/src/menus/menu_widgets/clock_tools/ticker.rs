use relm4::gtk::glib::{self, SourceId};
use std::time::Duration;

/// A repeating callback that can be switched on and off, so a page only wakes
/// up while it is on screen and has something moving. Stops when dropped.
#[derive(Debug, Default)]
pub(crate) struct Ticker(Option<SourceId>);

impl Ticker {
    pub(crate) fn set_active(
        &mut self,
        active: bool,
        interval: Duration,
        on_tick: impl Fn() + 'static,
    ) {
        if !active {
            self.stop();
        } else if self.0.is_none() {
            self.0 = Some(glib::timeout_add_local(interval, move || {
                on_tick();
                glib::ControlFlow::Continue
            }));
        }
    }

    fn stop(&mut self) {
        if let Some(id) = self.0.take() {
            id.remove();
        }
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        self.stop();
    }
}
