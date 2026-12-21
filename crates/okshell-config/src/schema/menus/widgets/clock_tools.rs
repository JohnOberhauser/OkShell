use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct ClockToolsConfig {
    /// Shown under the time in the clock tab.
    pub world_clocks: Vec<WorldClockConfig>,
    /// Length of a pomodoro focus round.
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    /// Focus rounds before a long break.
    pub rounds: u32,
}

impl Default for ClockToolsConfig {
    fn default() -> Self {
        Self {
            world_clocks: Vec::new(),
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            rounds: 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct WorldClockConfig {
    /// An identifier such as `Asia/Tokyo`.
    pub timezone: String,
    /// Shown instead of the timezone's city, unless empty.
    pub name: String,
}

impl WorldClockConfig {
    /// The city the timezone is named after.
    pub fn city(&self) -> String {
        let city = self.timezone.rsplit('/').next().unwrap_or_default();
        city.replace('_', " ")
    }

    pub fn display_name(&self) -> String {
        match self.name.trim() {
            "" => self.city(),
            name => name.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_clock_names() {
        let mut clock = WorldClockConfig {
            timezone: "America/Argentina/Buenos_Aires".to_string(),
            name: String::new(),
        };
        assert_eq!(clock.display_name(), "Buenos Aires");
        clock.name = " Office ".to_string();
        assert_eq!(clock.display_name(), "Office");
    }
}
