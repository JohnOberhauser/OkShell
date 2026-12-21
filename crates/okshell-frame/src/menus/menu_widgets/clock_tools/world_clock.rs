use okshell_config::schema::menus::WorldClockConfig;
use okshell_i18n::t;
use okshell_timers::{AlarmTime, format_alarm_time};
use relm4::gtk::{self, glib, pango, prelude::*};

const DAY_SECONDS: i64 = 24 * 3600;

/// One row in the Clock tab: a city, how far off it is, and its time.
#[derive(Debug)]
pub(crate) struct WorldClock {
    /// `None` if the system doesn't know the configured timezone.
    timezone: Option<glib::TimeZone>,
    difference: gtk::Label,
    time: gtk::Label,
}

impl WorldClock {
    /// Builds the row at the end of `container`.
    pub(crate) fn new(config: &WorldClockConfig, container: &gtk::Box) -> Self {
        let name = gtk::Label::builder()
            .label(config.display_name())
            .hexpand(true)
            .xalign(0.0)
            .ellipsize(pango::EllipsizeMode::End)
            .css_classes(["label-medium-bold"])
            .build();
        let difference = gtk::Label::builder()
            .css_classes(["label-small-variant"])
            .build();
        let time = gtk::Label::builder()
            .css_classes(["label-medium-bold", "clock-tools-time"])
            .build();

        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        row.append(&name);
        row.append(&difference);
        row.append(&time);
        container.append(&row);

        Self {
            timezone: glib::TimeZone::from_identifier(Some(&config.timezone)),
            difference,
            time,
        }
    }

    pub(crate) fn update(&self, format_24_h: bool) {
        let times = self.timezone.as_ref().and_then(|timezone| {
            let local = glib::DateTime::now_local().ok()?;
            let there = local.to_timezone(timezone).ok()?;
            Some((local, there))
        });
        let Some((local, there)) = times else {
            self.difference.set_label(&t!("world-clock-unknown"));
            self.time.set_label("");
            return;
        };

        let time = AlarmTime {
            hour: there.hour() as u8,
            minute: there.minute() as u8,
            days: 0,
        };
        self.time.set_label(&format_alarm_time(time, format_24_h));

        let local_offset = local.utc_offset().as_seconds();
        let offset = there.utc_offset().as_seconds();
        let difference = format_difference((offset - local_offset) / 60);
        let day = match day_difference(local.to_unix(), local_offset, offset) {
            0 => {
                self.difference.set_label(&difference);
                return;
            }
            1 => t!("world-clock-tomorrow"),
            -1 => t!("world-clock-yesterday"),
            // Two days apart, which happens for an hour a day between the
            // far ends of the date line.
            _ => there
                .format("%A")
                .map(|name| name.to_string())
                .unwrap_or_default(),
        };
        self.difference.set_label(&t!(
            "world-clock-day-difference",
            day = day,
            difference = difference
        ));
    }
}

/// How many calendar days `offset` is ahead of `local_offset`, both in seconds
/// east of UTC.
fn day_difference(unix_seconds: i64, local_offset: i64, offset: i64) -> i64 {
    let day = |offset: i64| (unix_seconds + offset).div_euclid(DAY_SECONDS);
    day(offset) - day(local_offset)
}

fn format_difference(minutes: i64) -> String {
    if minutes == 0 {
        return t!("world-clock-same-time");
    }
    let sign = if minutes < 0 { "-" } else { "+" };
    let (hours, minutes) = (minutes.abs() / 60, minutes.abs() % 60);
    if minutes == 0 {
        t!("world-clock-hours", sign = sign, hours = hours)
    } else {
        t!(
            "world-clock-hours-minutes",
            sign = sign,
            hours = hours,
            minutes = minutes
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 3600;

    #[test]
    fn differences() {
        assert_eq!(format_difference(0), "Same time");
        assert_eq!(format_difference(15 * 60), "+15h");
        assert_eq!(format_difference(-6 * 60), "-6h");
        assert_eq!(format_difference(-(3 * 60 + 30)), "-3h 30m");
        assert_eq!(format_difference(30), "+0h 30m");
    }

    #[test]
    fn days() {
        // 14:00 at UTC-6, 05:00 the next day at UTC+9.
        assert_eq!(day_difference(20 * HOUR, -6 * HOUR, 9 * HOUR), 1);
        assert_eq!(day_difference(20 * HOUR, 9 * HOUR, -6 * HOUR), -1);
        assert_eq!(day_difference(12 * HOUR, -6 * HOUR, 0), 0);
        // 23:30 at UTC-11 is 00:30 two days later at UTC+14.
        assert_eq!(day_difference(10 * HOUR + 1800, -11 * HOUR, 14 * HOUR), 2);
    }

    #[test]
    fn unknown_timezone_is_rejected() {
        assert!(glib::TimeZone::from_identifier(Some("Nowhere/Atlantis")).is_none());
    }
}
