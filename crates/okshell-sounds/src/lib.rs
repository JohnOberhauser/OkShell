use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::sounds::SoundKind;
use reactive_graph::traits::GetUntracked;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};
use std::borrow::Cow;
use std::error::Error;
use std::fs::File;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tracing::{error, warn};

const CAMERA_SHUTTER_SOUND: &[u8] = include_bytes!("../assets/camera-shutter.ogg");
const AUDIO_VOLUME_CHANGED_SOUND: &[u8] = include_bytes!("../assets/audio-volume-change.ogg");
const BATTERY_LOW_SOUND: &[u8] = include_bytes!("../assets/battery-low.ogg");
const POWER_PLUG_SOUND: &[u8] = include_bytes!("../assets/power-plug.ogg");
const POWER_UNPLUG_SOUND: &[u8] = include_bytes!("../assets/power-unplug.ogg");
const TIMER_SOUND: &[u8] = include_bytes!("../assets/timer.ogg");

/// The contents of a sound file.
type SoundData = Cow<'static, [u8]>;

pub fn play_shutter() {
    play(SoundKind::Screenshot, Duration::ZERO);
}

pub fn play_audio_volume_change() {
    // give volume changes a moment to happen
    play(SoundKind::VolumeChange, Duration::from_millis(50));
}

pub fn play_battery_low() {
    play(SoundKind::BatteryLow, Duration::ZERO);
}

pub fn play_power_plug_sound() {
    play(SoundKind::PowerPlugged, Duration::ZERO);
}

pub fn play_power_unplug_sound() {
    play(SoundKind::PowerUnplugged, Duration::ZERO);
}

pub fn play_timer() {
    play(SoundKind::Timer, Duration::ZERO);
}

/// A sound that repeats until this is dropped.
pub struct AlarmSound(Arc<AtomicBool>);

impl Drop for AlarmSound {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Repeats the timer sound. `None` if it's turned off in the settings.
pub fn play_alarm() -> Option<AlarmSound> {
    const STEP: Duration = Duration::from_millis(50);
    const PAUSE_STEPS: usize = 12;

    let file = enabled_sound(SoundKind::Timer)?;
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    std::thread::spawn(move || {
        let sound = load(SoundKind::Timer, file.as_deref());
        let Some(output) = open_output() else {
            return;
        };
        while !stopped.load(Ordering::Relaxed) {
            let Some(player) = start(&output, sound.clone()) else {
                return;
            };
            while !player.empty() && !stopped.load(Ordering::Relaxed) {
                std::thread::sleep(STEP);
            }
            for _ in 0..PAUSE_STEPS {
                if stopped.load(Ordering::Relaxed) {
                    return;
                }
                std::thread::sleep(STEP);
            }
        }
    });
    Some(AlarmSound(stop))
}

/// Checks that a file is in a format that can be played.
pub fn check_sound_file(path: &Path) -> Result<(), Box<dyn Error + Send + Sync>> {
    Decoder::try_from(File::open(path)?)?;
    Ok(())
}

fn play(kind: SoundKind, delay: Duration) {
    let Some(file) = enabled_sound(kind) else {
        return;
    };
    std::thread::spawn(move || {
        std::thread::sleep(delay);
        let sound = load(kind, file.as_deref());
        let Some(output) = open_output() else {
            return;
        };
        if let Some(player) = start(&output, sound) {
            player.sleep_until_end();
            // Very short sounds might not be heard without this.
            std::thread::sleep(Duration::from_millis(100));
        }
    });
}

/// `None` if the sound is turned off, otherwise its custom file if it has one.
fn enabled_sound(kind: SoundKind) -> Option<Option<PathBuf>> {
    let sounds = config_manager().config().sounds().get_untracked();
    sounds.is_enabled(kind).then(|| sounds.sound(kind).path())
}

/// Reads the custom file. Falls back to the built-in sound if it can't be
/// played, so that a moved file doesn't silence an alarm.
fn load(kind: SoundKind, file: Option<&Path>) -> SoundData {
    if let Some(path) = file {
        let data = check_sound_file(path).and_then(|()| Ok(std::fs::read(path)?));
        match data {
            Ok(data) => return Cow::Owned(data),
            Err(e) => warn!(
                "Cannot play {}, using the built-in sound: {e}",
                path.display()
            ),
        }
    }
    Cow::Borrowed(built_in(kind))
}

fn built_in(kind: SoundKind) -> &'static [u8] {
    match kind {
        SoundKind::VolumeChange => AUDIO_VOLUME_CHANGED_SOUND,
        SoundKind::BatteryLow => BATTERY_LOW_SOUND,
        SoundKind::PowerPlugged => POWER_PLUG_SOUND,
        SoundKind::PowerUnplugged => POWER_UNPLUG_SOUND,
        SoundKind::Screenshot => CAMERA_SHUTTER_SOUND,
        SoundKind::Timer => TIMER_SOUND,
    }
}

fn open_output() -> Option<MixerDeviceSink> {
    match DeviceSinkBuilder::open_default_sink() {
        Ok(mut output) => {
            output.log_on_drop(false);
            Some(output)
        }
        Err(e) => {
            error!("Cannot open the default audio device: {e}");
            None
        }
    }
}

fn start(output: &MixerDeviceSink, sound: SoundData) -> Option<Player> {
    match Decoder::try_from(Cursor::new(sound)) {
        Ok(decoder) => {
            let player = Player::connect_new(output.mixer());
            player.append(decoder);
            Some(player)
        }
        Err(e) => {
            error!("Cannot play a sound: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tenth of a second of silence.
    fn wav() -> Vec<u8> {
        let samples = [0u8; 1600];
        let mut wav = b"RIFF".to_vec();
        wav.extend((36 + samples.len() as u32).to_le_bytes());
        wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        wav.extend(8000u32.to_le_bytes());
        wav.extend(16000u32.to_le_bytes());
        wav.extend(b"\x02\0\x10\0data");
        wav.extend((samples.len() as u32).to_le_bytes());
        wav.extend(samples);
        wav
    }

    fn temp_file(name: &str, data: &[u8]) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("okshell-sounds-{}-{name}", std::process::id()));
        std::fs::write(&path, data).unwrap();
        path
    }

    #[test]
    fn built_in_sounds_decode() {
        for kind in SoundKind::all() {
            assert!(Decoder::try_from(Cursor::new(built_in(*kind))).is_ok());
        }
    }

    #[test]
    fn loads_a_custom_file() {
        let path = temp_file("custom.wav", &wav());
        let loaded = load(SoundKind::Timer, Some(&path));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(*loaded, *wav());
        assert!(Decoder::try_from(Cursor::new(loaded)).is_ok());
    }

    #[test]
    fn unplayable_files_fall_back_to_built_in() {
        let path = temp_file("text.ogg", b"not a sound");
        let loaded = load(SoundKind::Timer, Some(&path));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(*loaded, *TIMER_SOUND);

        let missing = load(SoundKind::Timer, Some(Path::new("/nonexistent.ogg")));
        assert_eq!(*missing, *TIMER_SOUND);
    }
}
