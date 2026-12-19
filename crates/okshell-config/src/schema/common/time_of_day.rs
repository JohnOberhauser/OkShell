use crate::schema::common::impl_patch_field;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::fmt;

/// A wall-clock time with minute precision, written as 24-hour `"HH:MM"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TimeOfDay {
    hour: u8,
    minute: u8,
}

impl TimeOfDay {
    /// `None` if `hour` isn't 0-23 or `minute` isn't 0-59.
    pub fn new(hour: u8, minute: u8) -> Option<Self> {
        (hour < 24 && minute < 60).then_some(Self { hour, minute })
    }

    pub fn hour(&self) -> u8 {
        self.hour
    }

    pub fn minute(&self) -> u8 {
        self.minute
    }

    /// Minutes since midnight, 0 - 1439.
    pub fn minutes_since_midnight(&self) -> u16 {
        self.hour as u16 * 60 + self.minute as u16
    }
}

impl fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

impl TryFrom<String> for TimeOfDay {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        let invalid = || format!("invalid time {s:?}, expected 24-hour \"HH:MM\"");
        let (hour, minute) = s.trim().split_once(':').ok_or_else(invalid)?;
        let hour = hour.parse().map_err(|_| invalid())?;
        let minute = minute.parse().map_err(|_| invalid())?;
        Self::new(hour, minute).ok_or_else(invalid)
    }
}

impl From<TimeOfDay> for String {
    fn from(t: TimeOfDay) -> Self {
        t.to_string()
    }
}

impl JsonSchema for TimeOfDay {
    fn schema_name() -> Cow<'static, str> {
        "TimeOfDay".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "description": "24-hour time, \"HH:MM\".",
            "pattern": "^([01]?[0-9]|2[0-3]):[0-5]?[0-9]$"
        })
    }
}

impl_patch_field!(TimeOfDay);

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<TimeOfDay, String> {
        TimeOfDay::try_from(s.to_string())
    }

    #[test]
    fn parses_and_formats() {
        assert_eq!(parse("20:00").unwrap(), TimeOfDay::new(20, 0).unwrap());
        assert_eq!(parse("7:5").unwrap().to_string(), "07:05");
        assert_eq!(parse("23:59").unwrap().minutes_since_midnight(), 1439);
    }

    #[test]
    fn rejects_out_of_range() {
        assert!(parse("24:00").is_err());
        assert!(parse("12:60").is_err());
        assert!(parse("noon").is_err());
        assert!(parse("12").is_err());
    }
}
