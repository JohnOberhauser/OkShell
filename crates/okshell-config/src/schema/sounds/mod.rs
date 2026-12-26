use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::schema::common::expand_home;

/// The sounds OkShell plays.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Sounds {
    /// Turns all of the sounds below off at once.
    pub enabled: bool,
    /// The output volume was changed or muted with a key or `okshellctl`.
    pub volume_change: Sound,
    /// The battery is almost empty. Repeats every minute.
    pub battery_low: Sound,
    pub power_plugged: Sound,
    pub power_unplugged: Sound,
    pub screenshot: Sound,
    /// Alarms, timers, and pomodoro phases.
    pub timer: Sound,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Sound {
    pub enabled: bool,
    /// An Ogg Vorbis, MP3, FLAC, or WAV file; unset means the built-in sound.
    /// `~` is expanded.
    pub file: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundKind {
    VolumeChange,
    BatteryLow,
    PowerPlugged,
    PowerUnplugged,
    Screenshot,
    Timer,
}

impl Default for Sounds {
    fn default() -> Self {
        Self {
            enabled: true,
            volume_change: Sound::default(),
            battery_low: Sound::default(),
            power_plugged: Sound::default(),
            power_unplugged: Sound::default(),
            screenshot: Sound::default(),
            timer: Sound::default(),
        }
    }
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            enabled: true,
            file: None,
        }
    }
}

impl Sound {
    /// The configured file, or `None` for the built-in sound.
    pub fn path(&self) -> Option<PathBuf> {
        let file = self.file.as_deref()?.trim();
        (!file.is_empty()).then(|| expand_home(file))
    }
}

impl SoundKind {
    pub fn all() -> &'static [SoundKind] {
        &[
            SoundKind::VolumeChange,
            SoundKind::BatteryLow,
            SoundKind::PowerPlugged,
            SoundKind::PowerUnplugged,
            SoundKind::Screenshot,
            SoundKind::Timer,
        ]
    }
}

impl Sounds {
    pub fn sound(&self, kind: SoundKind) -> &Sound {
        match kind {
            SoundKind::VolumeChange => &self.volume_change,
            SoundKind::BatteryLow => &self.battery_low,
            SoundKind::PowerPlugged => &self.power_plugged,
            SoundKind::PowerUnplugged => &self.power_unplugged,
            SoundKind::Screenshot => &self.screenshot,
            SoundKind::Timer => &self.timer,
        }
    }

    pub fn sound_mut(&mut self, kind: SoundKind) -> &mut Sound {
        match kind {
            SoundKind::VolumeChange => &mut self.volume_change,
            SoundKind::BatteryLow => &mut self.battery_low,
            SoundKind::PowerPlugged => &mut self.power_plugged,
            SoundKind::PowerUnplugged => &mut self.power_unplugged,
            SoundKind::Screenshot => &mut self.screenshot,
            SoundKind::Timer => &mut self.timer,
        }
    }

    /// Whether this sound should play, given its own switch and the one for all.
    pub fn is_enabled(&self, kind: SoundKind) -> bool {
        self.enabled && self.sound(kind).enabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_config_keeps_the_other_defaults() {
        let sounds: Sounds =
            serde_yaml::from_str("screenshot:\n  enabled: false\ntimer:\n  file: /a.ogg\n")
                .unwrap();
        assert!(!sounds.is_enabled(SoundKind::Screenshot));
        assert!(sounds.is_enabled(SoundKind::Timer));
        assert_eq!(sounds.timer.path(), Some(PathBuf::from("/a.ogg")));
        assert_eq!(sounds.battery_low, Sound::default());
    }

    #[test]
    fn main_switch_turns_every_sound_off() {
        let sounds = Sounds {
            enabled: false,
            ..Sounds::default()
        };
        assert!(SoundKind::all().iter().all(|k| !sounds.is_enabled(*k)));
    }

    #[test]
    fn blank_file_means_built_in() {
        let sound = Sound {
            file: Some("  ".into()),
            ..Sound::default()
        };
        assert_eq!(sound.path(), None);
    }
}
