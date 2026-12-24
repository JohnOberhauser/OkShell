//! The apps that are playing or recording.

use crate::audio_devices::AudioDirection;
use crate::audio_service;
use std::collections::HashMap;
use std::sync::Arc;
use wayle_audio::core::stream::AudioStream;

/// The apps playing or recording right now, in the order they started.
pub fn audio_apps(direction: AudioDirection) -> Vec<Arc<AudioStream>> {
    let audio = audio_service();
    let mut streams = match direction {
        AudioDirection::Output => audio.playback_streams.get(),
        AudioDirection::Input => audio.recording_streams.get(),
    };
    streams.retain(|stream| is_app(stream));
    streams.sort_by_key(|stream| stream.key.index);
    streams
}

/// Leaves out what isn't an app to the user: system sounds, visualizers
/// and others that record what an output plays rather than a microphone, and
/// speech-dispatcher's placeholder for when no voice is installed.
fn is_app(stream: &AudioStream) -> bool {
    const NO_VOICE: &str = "speech-dispatcher-dummy";
    let names = [stream.application_name.get(), Some(stream.name.get())];
    if names.iter().flatten().any(|name| name == NO_VOICE) {
        return false;
    }

    let properties = stream.properties.get();
    let own = stream.pid.get() == Some(std::process::id())
        || own_program().is_some_and(|program| played_by(&properties, &program));
    if own || is_system_sound(&properties) {
        return false;
    }

    let records_output = || {
        // How PipeWire apps ask for it, like cava in the bar.
        if properties
            .get("stream.capture.sink")
            .is_some_and(|v| v == "true")
        {
            return true;
        }
        let index = stream.device_index.get();
        let inputs = audio_service().input_devices.get();
        inputs
            .iter()
            .any(|device| device.key.index == index && device.is_monitor.get())
    };
    let recording = stream.key.stream_type == wayle_audio::types::stream::StreamType::Record;
    !(recording && records_output())
}

/// The file name of the running program.
fn own_program() -> Option<String> {
    let path = std::env::current_exe().ok()?;
    Some(path.file_name()?.to_string_lossy().into_owned())
}

/// Whether `program` plays this through PipeWire's ALSA plugin, as OkShell does
/// for its sounds. Those streams can come without a process id, but are named
/// after the program.
fn played_by(properties: &HashMap<String, String>, program: &str) -> bool {
    // Linux adds this when the file was replaced, as an update does.
    let clean = |name: &str| name.trim_end_matches(" (deleted)").to_string();
    let program = clean(program);
    let is = |key: &str, prefix: &str, suffix: &str| {
        properties
            .get(key)
            .and_then(|value| value.strip_prefix(prefix)?.strip_suffix(suffix))
            .is_some_and(|name| clean(name) == program)
    };
    is("node.name", "alsa_playback.", "") || is("application.name", "PipeWire ALSA [", "]")
}

/// Short sounds that apps and desktops play for an event, like a new message.
fn is_system_sound(properties: &HashMap<String, String>) -> bool {
    properties.get("media.role").is_some_and(|role| {
        // PulseAudio's name for it, then PipeWire's.
        role.eq_ignore_ascii_case("event") || role.eq_ignore_ascii_case("notification")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn properties(key: &str, value: &str) -> HashMap<String, String> {
        HashMap::from([(key.to_string(), value.to_string())])
    }

    #[test]
    fn finds_own_sounds_without_a_process_id() {
        for (key, value) in [
            ("node.name", "alsa_playback.okshell"),
            ("node.name", "alsa_playback.okshell (deleted)"),
            ("application.name", "PipeWire ALSA [okshell]"),
        ] {
            let properties = properties(key, value);
            assert!(played_by(&properties, "okshell"), "{value}");
            assert!(played_by(&properties, "okshell (deleted)"), "{value}");
        }
    }

    #[test]
    fn keeps_other_apps() {
        for (key, value) in [
            ("node.name", "alsa_playback.mpv"),
            ("node.name", "alsa_playback.okshell-player"),
            ("node.name", "Firefox"),
            ("application.name", "PipeWire ALSA [mpv]"),
        ] {
            assert!(!played_by(&properties(key, value), "okshell"), "{value}");
        }
    }

    #[test]
    fn tells_system_sounds_from_media() {
        for role in ["event", "Notification"] {
            assert!(is_system_sound(&properties("media.role", role)), "{role}");
        }
        for role in ["music", "Movie", "Communication"] {
            assert!(!is_system_sound(&properties("media.role", role)), "{role}");
        }
        assert!(!is_system_sound(&HashMap::new()));
    }
}
