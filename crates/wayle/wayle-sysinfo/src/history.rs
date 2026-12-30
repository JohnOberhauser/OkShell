use std::{
    collections::VecDeque,
    sync::{Arc, PoisonError, RwLock},
    time::{Duration, Instant},
};

/// How far back a [`History`] goes.
pub const HISTORY_WINDOW: Duration = Duration::from_secs(5 * 60);

/// Readings from the last few minutes, oldest first.
///
/// Every poll is recorded, also when the value didn't change, so the readings are
/// evenly spaced. There are none for the time polling was paused, which happens
/// while nothing watches the metric. Clones share the same readings.
#[derive(Debug)]
pub struct History<T> {
    samples: Arc<RwLock<VecDeque<(Instant, T)>>>,
}

impl<T> Clone for History<T> {
    fn clone(&self) -> Self {
        Self {
            samples: Arc::clone(&self.samples),
        }
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self {
            samples: Arc::default(),
        }
    }
}

impl<T> History<T> {
    pub(crate) fn record(&self, now: Instant, value: T) {
        let mut samples = self.samples.write().unwrap_or_else(PoisonError::into_inner);
        samples.push_back((now, value));
        // Keep one reading from before the window, so a line drawn through them
        // reaches its start.
        while samples
            .get(1)
            .is_some_and(|(time, _)| now.duration_since(*time) >= HISTORY_WINDOW)
        {
            samples.pop_front();
        }
    }

    /// Maps each reading, leaving out those for which `map` returns `None`.
    pub fn filter_map<R>(&self, map: impl Fn(&T) -> Option<R>) -> Vec<(Instant, R)> {
        self.samples
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter_map(|(time, value)| Some((*time, map(value)?)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_readings_are_dropped_except_one() {
        let history = History::default();
        let start = Instant::now();
        for minute in 0..=8u32 {
            history.record(start + Duration::from_secs(60) * minute, minute);
        }
        let values: Vec<u32> = history
            .filter_map(|value| Some(*value))
            .into_iter()
            .map(|(_, value)| value)
            .collect();
        assert_eq!(values, [3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn unchanged_values_are_recorded() {
        let history = History::default();
        let now = Instant::now();
        history.record(now, 1);
        history.clone().record(now, 1);
        assert_eq!(history.filter_map(|value| Some(*value)).len(), 2);
    }
}
