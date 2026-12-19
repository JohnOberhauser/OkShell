use crate::common_widgets::option_list::{OptionItem, OptionsList};
use okshell_i18n::t;
use okshell_screenshot::AUDIO_MIX_SINK_NAME;
use std::sync::Arc;
use wayle_audio::core::device::input::InputDevice;

/// Which audio row an option belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioKind {
    /// What's playing: monitor sources of output devices.
    Speakers,
    /// Microphones and other real inputs.
    Microphone,
}

impl AudioKind {
    fn matches(self, device: &InputDevice) -> bool {
        let is_monitor = device.is_monitor.get();
        match self {
            AudioKind::Speakers => is_monitor,
            AudioKind::Microphone => !is_monitor,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AudioOption {
    pub kind: AudioKind,
    /// `None` means this kind of audio is not recorded.
    pub value: Option<Arc<InputDevice>>,
}

impl AudioOption {
    pub fn off(kind: AudioKind) -> Self {
        AudioOption { kind, value: None }
    }
}

impl OptionItem for AudioOption {
    fn label(&self) -> String {
        get_audio_option_label(self)
    }

    fn icon_name(&self) -> Option<String> {
        Some(get_audio_option_icon_name(self))
    }
}

/// "Off" followed by the devices of `kind`, hiding the recorder's own temporary mix.
pub fn audio_options(kind: AudioKind, devices: &[Arc<InputDevice>]) -> Vec<AudioOption> {
    std::iter::once(AudioOption::off(kind))
        .chain(
            devices
                .iter()
                .filter(|d| kind.matches(d))
                .filter(|d| !d.name.get().starts_with(AUDIO_MIX_SINK_NAME))
                .map(|d| AudioOption {
                    kind,
                    value: Some(d.clone()),
                }),
        )
        .collect()
}

pub fn get_audio_option_label(option: &AudioOption) -> String {
    match (&option.value, option.kind) {
        (Some(source), AudioKind::Speakers) => {
            // Monitor sources are named "Monitor of <output>"; the row already says speakers.
            let description = source.description.get();
            description
                .strip_prefix("Monitor of ")
                .map(str::to_string)
                .unwrap_or(description)
        }
        (Some(source), AudioKind::Microphone) => source.description.get(),
        (None, AudioKind::Speakers) => t!("screen-record-no-speaker-audio"),
        (None, AudioKind::Microphone) => t!("screen-record-no-microphone"),
    }
}

pub fn get_audio_option_icon_name(option: &AudioOption) -> String {
    match (option.value.is_some(), option.kind) {
        (true, AudioKind::Speakers) => "audio-volume-medium-symbolic",
        (false, AudioKind::Speakers) => "audio-volume-muted-symbolic",
        (true, AudioKind::Microphone) => "microphone-sensitivity-medium-symbolic",
        (false, AudioKind::Microphone) => "microphone-sensitivity-muted-symbolic",
    }
    .to_string()
}

pub type AudioOptionsList = OptionsList<AudioOption>;
