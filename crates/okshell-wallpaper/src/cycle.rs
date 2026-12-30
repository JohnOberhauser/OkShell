//! Changes the wallpaper automatically at the configured interval.
//!
//! The interval counts from the last wallpaper change, including one made by
//! hand and one from before a restart, so long intervals work even if the shell
//! doesn't stay running. Changing the cycle settings starts a new interval.

use okshell_cache::wallpaper::{set_wallpaper, wallpaper_changed_at, wallpaper_path};
use okshell_common::wallpaper_grid::wallpaper_files;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::wallpaper::{CycleOrder, WallpaperStoreFields};
use reactive_graph::effect::Effect;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tracing::warn;

/// Longest wait between looks at the wall clock. Timeouts run on the monotonic
/// clock, so one long timeout would miss suspend/resume and clock changes.
const MAX_WAIT: Duration = Duration::from_secs(15);

thread_local! {
    static TIMEOUT: RefCell<Option<glib::SourceId>> = const { RefCell::new(None) };
    /// The interval never counts from before this moment.
    static NOT_BEFORE: Cell<SystemTime> = const { Cell::new(SystemTime::UNIX_EPOCH) };
}

/// Starts following the cycle settings. Must be called on the GTK main thread.
pub fn start() {
    Effect::new(move |previous: Option<Option<Duration>>| {
        let wallpaper = || config_manager().config().wallpaper();
        let enabled = wallpaper().cycle_enabled().get();
        let interval = wallpaper().cycle_interval().get();
        let unit = wallpaper().cycle_interval_unit().get();
        let period = enabled.then(|| unit.duration(interval));

        if previous != Some(period) {
            // At startup, carry on from the last change if there was one.
            if previous.is_some() || wallpaper_changed_at().is_none() {
                NOT_BEFORE.set(SystemTime::now());
            }
            schedule(period);
        }
        period
    });
}

/// Replaces the pending timeout, or only removes it if `period` is `None`.
fn schedule(period: Option<Duration>) {
    TIMEOUT.with_borrow_mut(|timeout| {
        if let Some(id) = timeout.take() {
            id.remove();
        }
        *timeout = period.map(|period| {
            let wait = remaining(last_change(), SystemTime::now(), period).min(MAX_WAIT);
            glib::timeout_add_local_once(wait, move || {
                // This one has fired, so it must not be removed anymore.
                TIMEOUT.take();
                if remaining(last_change(), SystemTime::now(), period).is_zero() {
                    change_wallpaper();
                    NOT_BEFORE.set(SystemTime::now());
                }
                schedule(Some(period));
            })
        });
    });
}

fn last_change() -> SystemTime {
    let not_before = NOT_BEFORE.get();
    wallpaper_changed_at().map_or(not_before, |changed| changed.max(not_before))
}

/// Time left until the next change. Zero if `last` is in the future, which
/// means the clock was set back: changing now gets a usable time again.
fn remaining(last: SystemTime, now: SystemTime, period: Duration) -> Duration {
    now.duration_since(last)
        .map_or(Duration::ZERO, |elapsed| period.saturating_sub(elapsed))
}

fn change_wallpaper() {
    let wallpaper = || config_manager().config().wallpaper();
    let dir = wallpaper().wallpaper_dir().get_untracked();
    let files = wallpaper_files(Path::new(&dir));
    if files.is_empty() {
        warn!("no wallpapers to cycle through in {dir:?}");
        return;
    }

    let order = wallpaper().cycle_order().get_untracked();
    if let Some(next) = pick_next(&files, wallpaper_path().as_deref(), order, |len| {
        glib::random_int_range(0, len as i32) as usize
    }) {
        set_wallpaper(next);
    }
}

/// The wallpaper to show after `current`, or `None` if there is no other one.
/// `files` must be sorted. `random` returns an index below the given length.
fn pick_next<'a>(
    files: &'a [PathBuf],
    current: Option<&Path>,
    order: CycleOrder,
    random: impl FnOnce(usize) -> usize,
) -> Option<&'a PathBuf> {
    let others: Vec<&PathBuf> = files
        .iter()
        .filter(|file| Some(file.as_path()) != current)
        .collect();
    if others.is_empty() {
        return None;
    }

    match order {
        // By comparing, this also continues from the right place if the current
        // file has been deleted.
        CycleOrder::InOrder => others
            .iter()
            .find(|file| current.is_some_and(|current| file.as_path() > current))
            .or(others.first())
            .copied(),
        CycleOrder::Random => others.get(random(others.len())).copied(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    fn in_order(names: &[&str], current: Option<&str>) -> Option<PathBuf> {
        let current = current.map(Path::new);
        pick_next(&files(names), current, CycleOrder::InOrder, |_| 0).cloned()
    }

    #[test]
    fn in_order_advances_and_wraps() {
        let names = ["/a", "/b", "/c"];
        assert_eq!(in_order(&names, None), Some("/a".into()));
        assert_eq!(in_order(&names, Some("/a")), Some("/b".into()));
        assert_eq!(in_order(&names, Some("/c")), Some("/a".into()));
    }

    #[test]
    fn in_order_continues_after_a_deleted_file() {
        assert_eq!(in_order(&["/a", "/c"], Some("/b")), Some("/c".into()));
    }

    #[test]
    fn nothing_to_change_to() {
        assert_eq!(in_order(&["/a"], Some("/a")), None);
        assert_eq!(in_order(&[], None), None);
    }

    #[test]
    fn random_never_repeats_the_current_one() {
        let files = files(&["/a", "/b", "/c"]);
        for i in 0..2 {
            let next = pick_next(&files, Some(Path::new("/b")), CycleOrder::Random, |len| {
                assert_eq!(len, 2);
                i
            });
            assert_ne!(next, Some(&PathBuf::from("/b")));
        }
    }

    #[test]
    fn remaining_time() {
        let start = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);
        let secs = Duration::from_secs;
        assert_eq!(remaining(start, start + secs(20), secs(60)), secs(40));
        assert_eq!(remaining(start, start + secs(90), secs(60)), secs(0));
        assert_eq!(remaining(start, start - secs(90), secs(60)), secs(0));
    }
}
