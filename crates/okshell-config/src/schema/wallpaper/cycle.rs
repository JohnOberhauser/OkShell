use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::schema::common::impl_patch_field;
use okshell_i18n::t;

/// Shortest time between wallpapers. Loading and filtering a large image can
/// take a while, so anything faster would never settle.
const MIN_INTERVAL_SECS: u32 = 5;

/// The order wallpapers are cycled in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum CycleOrder {
    InOrder,
    Random,
}

impl_patch_field!(CycleOrder);

impl CycleOrder {
    pub fn to_index(&self) -> u32 {
        match self {
            CycleOrder::InOrder => 0,
            CycleOrder::Random => 1,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => CycleOrder::InOrder,
            _ => CycleOrder::Random,
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            CycleOrder::InOrder => t!("cycle-order-in-order"),
            CycleOrder::Random => t!("cycle-order-random"),
        }
    }

    pub fn display_names() -> Vec<String> {
        Self::all().iter().map(|p| p.display_name()).collect()
    }

    pub fn all() -> &'static [CycleOrder] {
        &[CycleOrder::InOrder, CycleOrder::Random]
    }
}

/// The unit of the time between wallpapers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum CycleUnit {
    Seconds,
    Minutes,
    Hours,
    Days,
}

impl_patch_field!(CycleUnit);

impl CycleUnit {
    pub fn to_index(&self) -> u32 {
        match self {
            CycleUnit::Seconds => 0,
            CycleUnit::Minutes => 1,
            CycleUnit::Hours => 2,
            CycleUnit::Days => 3,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => CycleUnit::Seconds,
            1 => CycleUnit::Minutes,
            2 => CycleUnit::Hours,
            _ => CycleUnit::Days,
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            CycleUnit::Seconds => t!("cycle-unit-seconds"),
            CycleUnit::Minutes => t!("cycle-unit-minutes"),
            CycleUnit::Hours => t!("cycle-unit-hours"),
            CycleUnit::Days => t!("cycle-unit-days"),
        }
    }

    pub fn display_names() -> Vec<String> {
        Self::all().iter().map(|p| p.display_name()).collect()
    }

    pub fn all() -> &'static [CycleUnit] {
        &[
            CycleUnit::Seconds,
            CycleUnit::Minutes,
            CycleUnit::Hours,
            CycleUnit::Days,
        ]
    }

    /// The smallest interval allowed in this unit.
    pub fn min_interval(&self) -> u32 {
        match self {
            CycleUnit::Seconds => MIN_INTERVAL_SECS,
            _ => 1,
        }
    }

    /// The length of `interval` in this unit, raised to the minimum if needed.
    pub fn duration(&self, interval: u32) -> Duration {
        let unit_secs = match self {
            CycleUnit::Seconds => 1,
            CycleUnit::Minutes => 60,
            CycleUnit::Hours => 60 * 60,
            CycleUnit::Days => 24 * 60 * 60,
        };
        Duration::from_secs(u64::from(interval.max(self.min_interval())) * unit_secs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        assert_eq!(CycleUnit::Seconds.duration(30).as_secs(), 30);
        assert_eq!(CycleUnit::Minutes.duration(2).as_secs(), 120);
        assert_eq!(CycleUnit::Days.duration(1).as_secs(), 86_400);
    }

    #[test]
    fn short_intervals_are_raised() {
        assert_eq!(CycleUnit::Seconds.duration(0).as_secs(), 5);
        assert_eq!(CycleUnit::Hours.duration(0).as_secs(), 3600);
    }
}
