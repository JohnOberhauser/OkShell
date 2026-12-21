use relm4::gtk::glib;
use serde::{Deserialize, Serialize};

pub const SNOOZE_MINUTES: i64 = 10;
/// Stop ringing after this long if nobody reacts. An alarm then counts as
/// missed.
pub(crate) const RING_LIMIT_MS: i64 = 5 * 60_000;
const HOUR_MS: i64 = 3_600_000;

/// What the user sets for an alarm.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlarmTime {
    /// Local time, 0-23.
    pub hour: u8,
    pub minute: u8,
    /// The days to repeat on, Monday in the lowest bit. 0 rings only once.
    pub days: u8,
}

impl AlarmTime {
    pub const EVERY_DAY: u8 = 0b111_1111;
    pub const WEEKDAYS: u8 = 0b001_1111;

    /// The first time this comes up after `after_ms`.
    fn next_after(&self, after_ms: i64, tz: &glib::TimeZone) -> Option<i64> {
        let after = glib::DateTime::from_unix_utc(after_ms.div_euclid(1000))
            .and_then(|t| t.to_timezone(tz))
            .ok()?;
        // Up to a week ahead, plus today again for when it already passed.
        (0..=7).find_map(|offset| {
            let day = after.add_days(offset).ok()?;
            if self.days != 0 && self.days & (1 << (day.day_of_week() - 1)) == 0 {
                return None;
            }
            let at = glib::DateTime::new(
                tz,
                day.year(),
                day.month(),
                day.day_of_month(),
                self.hour.into(),
                self.minute.into(),
                0.0,
            )
            .ok()?
            .to_unix()
                * 1000;
            (at > after_ms).then_some(at)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alarm {
    pub id: u64,
    pub time: AlarmTime,
    pub enabled: bool,
    /// Rings at the first matching time after this. Working the time out from
    /// here, instead of storing it, keeps it right when the timezone changes.
    armed_at_ms: i64,
    pub snoozed_until_ms: Option<i64>,
}

impl Alarm {
    /// Whether it will still ring. One that rings once is disabled as soon as
    /// it does, but can be snoozed.
    pub fn is_on(&self) -> bool {
        self.enabled || self.snoozed_until_ms.is_some()
    }

    /// The latest time it should have rung by now, if it has not yet.
    fn take_due(&mut self, now_ms: i64, tz: &glib::TimeZone) -> Option<i64> {
        // The clock was far ahead when this was armed and has been corrected.
        if self.armed_at_ms > now_ms + HOUR_MS {
            self.armed_at_ms = now_ms;
        }

        let mut due = self.snoozed_until_ms.filter(|until| *until <= now_ms);
        if self.enabled {
            let mut after = self.armed_at_ms;
            while let Some(at) = self.time.next_after(after, tz).filter(|at| *at <= now_ms) {
                due = due.max(Some(at));
                after = at;
            }
            if after != self.armed_at_ms {
                self.armed_at_ms = now_ms;
                self.enabled = self.time.days != 0;
            }
        }
        if due.is_some() {
            self.snoozed_until_ms = None;
        }
        due
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ringing {
    pub alarm_ids: Vec<u64>,
    /// Also tells one ringing from the next.
    pub since_ms: i64,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alarms {
    /// Ordered by time of day.
    pub list: Vec<Alarm>,
    #[serde(skip)]
    pub ringing: Option<Ringing>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct AlarmChanges {
    pub started_ringing: bool,
    pub missed: Vec<AlarmTime>,
}

impl Alarms {
    pub fn get(&self, id: u64) -> Option<&Alarm> {
        self.list.iter().find(|a| a.id == id)
    }

    /// The time of the alarm that is ringing.
    pub fn ringing_time(&self) -> Option<AlarmTime> {
        let id = self.ringing.as_ref()?.alarm_ids.first()?;
        self.get(*id).map(|a| a.time)
    }

    pub(crate) fn is_active(&self) -> bool {
        self.ringing.is_some() || self.list.iter().any(|a| a.snoozed_until_ms.is_some())
    }

    pub(crate) fn add(&mut self, time: AlarmTime, now_ms: i64) {
        self.list.push(Alarm {
            id: self.list.iter().map(|a| a.id).max().unwrap_or(0) + 1,
            time,
            enabled: true,
            armed_at_ms: now_ms,
            snoozed_until_ms: None,
        });
        self.sort();
    }

    /// Changes the time of an alarm, which also turns it on.
    pub(crate) fn set_time(&mut self, id: u64, time: AlarmTime, now_ms: i64) {
        if let Some(alarm) = self.list.iter_mut().find(|a| a.id == id) {
            alarm.time = time;
        }
        self.set_enabled(id, true, now_ms);
        self.sort();
    }

    pub(crate) fn set_enabled(&mut self, id: u64, enabled: bool, now_ms: i64) {
        self.stop_ringing(id);
        if let Some(alarm) = self.list.iter_mut().find(|a| a.id == id) {
            alarm.enabled = enabled;
            alarm.armed_at_ms = now_ms;
            alarm.snoozed_until_ms = None;
        }
    }

    pub(crate) fn delete(&mut self, id: u64) {
        self.stop_ringing(id);
        self.list.retain(|a| a.id != id);
    }

    pub(crate) fn dismiss(&mut self) {
        self.ringing = None;
    }

    pub(crate) fn snooze(&mut self, now_ms: i64) {
        let Some(ringing) = self.ringing.take() else {
            return;
        };
        for alarm in &mut self.list {
            if ringing.alarm_ids.contains(&alarm.id) {
                alarm.snoozed_until_ms = Some(now_ms + SNOOZE_MINUTES * 60_000);
            }
        }
    }

    /// Rings the alarms that are due. Those due more than `missed_after_ms`
    /// ago are reported as missed instead.
    pub(crate) fn advance(
        &mut self,
        now_ms: i64,
        tz: &glib::TimeZone,
        missed_after_ms: i64,
    ) -> AlarmChanges {
        let mut changes = AlarmChanges::default();

        if let Some(ringing) = self
            .ringing
            .take_if(|r| now_ms - r.since_ms >= RING_LIMIT_MS)
        {
            changes.missed.extend(
                ringing
                    .alarm_ids
                    .iter()
                    .filter_map(|id| self.get(*id))
                    .map(|a| a.time),
            );
        }

        for alarm in &mut self.list {
            let Some(at) = alarm.take_due(now_ms, tz) else {
                continue;
            };
            if now_ms - at > missed_after_ms {
                changes.missed.push(alarm.time);
            } else if let Some(ringing) = &mut self.ringing {
                if !ringing.alarm_ids.contains(&alarm.id) {
                    ringing.alarm_ids.push(alarm.id);
                }
            } else {
                self.ringing = Some(Ringing {
                    alarm_ids: vec![alarm.id],
                    since_ms: now_ms,
                });
                changes.started_ringing = true;
            }
        }
        changes
    }

    fn stop_ringing(&mut self, id: u64) {
        if let Some(ringing) = &mut self.ringing {
            ringing.alarm_ids.retain(|a| *a != id);
            if ringing.alarm_ids.is_empty() {
                self.ringing = None;
            }
        }
    }

    fn sort(&mut self) {
        self.list.sort_by_key(|a| (a.time.hour, a.time.minute));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: i64 = 60_000;
    const DAY: i64 = 24 * HOUR_MS;
    /// Monday 2024-01-01 00:00 UTC.
    const MONDAY: i64 = 1_704_067_200_000;

    fn time(hour: u8, minute: u8, days: u8) -> AlarmTime {
        AlarmTime { hour, minute, days }
    }

    fn with_alarm(time: AlarmTime, now_ms: i64) -> Alarms {
        let mut alarms = Alarms::default();
        alarms.add(time, now_ms);
        alarms
    }

    fn advance(alarms: &mut Alarms, now_ms: i64) -> AlarmChanges {
        alarms.advance(now_ms, &glib::TimeZone::utc(), MINUTE)
    }

    #[test]
    fn next_time_follows_days_and_timezone() {
        let utc = glib::TimeZone::utc();
        let at_8 = MONDAY + 8 * HOUR_MS;
        assert_eq!(time(8, 0, 0).next_after(MONDAY, &utc), Some(at_8));
        assert_eq!(time(8, 0, 0).next_after(at_8, &utc), Some(at_8 + DAY));
        // Mondays only: a full week later once it has passed.
        assert_eq!(time(8, 0, 1).next_after(at_8, &utc), Some(at_8 + 7 * DAY));
        // Sundays only.
        assert_eq!(
            time(8, 0, 1 << 6).next_after(MONDAY, &utc),
            Some(at_8 + 6 * DAY)
        );
        let west = glib::TimeZone::from_offset(-6 * 3600);
        assert_eq!(
            time(8, 0, 0).next_after(MONDAY, &west),
            Some(at_8 + 6 * HOUR_MS)
        );
    }

    #[test]
    fn single_alarm_rings_once() {
        let mut alarms = with_alarm(time(8, 0, 0), MONDAY);
        let at = MONDAY + 8 * HOUR_MS;
        assert_eq!(advance(&mut alarms, at - 1), AlarmChanges::default());
        assert!(advance(&mut alarms, at).started_ringing);
        assert!(!alarms.list[0].is_on());
        // Still ringing, but not started again.
        assert!(!advance(&mut alarms, at + 1000).started_ringing);
        alarms.dismiss();
        assert_eq!(advance(&mut alarms, at + DAY), AlarmChanges::default());
    }

    #[test]
    fn repeating_alarm_stays_on() {
        let mut alarms = with_alarm(time(8, 0, AlarmTime::EVERY_DAY), MONDAY);
        let at = MONDAY + 8 * HOUR_MS;
        assert!(advance(&mut alarms, at).started_ringing);
        alarms.dismiss();
        // A small step back of the clock must not ring it again.
        assert_eq!(advance(&mut alarms, at - 5000), AlarmChanges::default());
        assert_eq!(advance(&mut alarms, at), AlarmChanges::default());
        assert!(advance(&mut alarms, at + DAY).started_ringing);
    }

    #[test]
    fn snoozed_alarm_rings_again() {
        let mut alarms = with_alarm(time(8, 0, 0), MONDAY);
        let at = MONDAY + 8 * HOUR_MS;
        advance(&mut alarms, at);
        alarms.snooze(at);
        assert!(alarms.ringing.is_none() && alarms.list[0].is_on());
        let again = at + SNOOZE_MINUTES * MINUTE;
        assert!(!advance(&mut alarms, again - 1).started_ringing);
        assert!(advance(&mut alarms, again).started_ringing);
        alarms.snooze(again);
        alarms.set_enabled(1, false, again);
        assert!(!advance(&mut alarms, again + DAY).started_ringing);
    }

    #[test]
    fn slept_through_alarm_is_missed_once() {
        let mut alarms = with_alarm(time(8, 0, AlarmTime::EVERY_DAY), MONDAY);
        // Asleep for two of its times.
        let changes = advance(&mut alarms, MONDAY + DAY + 12 * HOUR_MS);
        assert!(!changes.started_ringing && alarms.ringing.is_none());
        assert_eq!(changes.missed.len(), 1);
        // Back just in time for the second one.
        let mut alarms = with_alarm(time(8, 0, AlarmTime::EVERY_DAY), MONDAY);
        let changes = advance(&mut alarms, MONDAY + DAY + 8 * HOUR_MS + 1000);
        assert!(changes.started_ringing && changes.missed.is_empty());
    }

    #[test]
    fn ignored_alarm_stops_and_is_missed() {
        let mut alarms = with_alarm(time(8, 0, 0), MONDAY);
        let at = MONDAY + 8 * HOUR_MS;
        advance(&mut alarms, at);
        let changes = advance(&mut alarms, at + RING_LIMIT_MS);
        assert_eq!(changes.missed, [time(8, 0, 0)]);
        assert!(alarms.ringing.is_none());
    }

    #[test]
    fn deleting_one_of_two_ringing_alarms_keeps_ringing() {
        let mut alarms = with_alarm(time(8, 0, 0), MONDAY);
        alarms.add(time(8, 0, 1), MONDAY);
        advance(&mut alarms, MONDAY + 8 * HOUR_MS);
        alarms.delete(1);
        assert!(alarms.ringing.is_some());
        alarms.delete(2);
        assert!(alarms.ringing.is_none());
    }

    #[test]
    fn alarm_armed_with_a_wrong_clock_recovers() {
        let mut alarms = with_alarm(time(8, 0, 0), MONDAY + 100 * DAY);
        advance(&mut alarms, MONDAY);
        assert!(advance(&mut alarms, MONDAY + 8 * HOUR_MS).started_ringing);
    }
}
