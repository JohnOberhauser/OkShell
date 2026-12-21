use super::SensorUsage;
use futures::StreamExt;
use futures::stream::{BoxStream, select_all};
use std::sync::Arc;
use wayle_audio::AudioService;
use wayle_audio::core::stream::AudioStream;

/// PulseAudio's index for "no device".
const NO_DEVICE: u32 = u32::MAX;

pub(super) async fn watch(audio: &AudioService, publish: impl Fn(SensorUsage)) {
    loop {
        let streams = audio.recording_streams.get();

        let mut changes: Vec<BoxStream<'static, ()>> = vec![
            audio.recording_streams.watch().map(|_| ()).boxed(),
            audio.input_devices.watch().map(|_| ()).boxed(),
        ];
        // Pausing or moving a stream changes the stream, not the list.
        for stream in &streams {
            changes.push(stream.corked.watch().map(|_| ()).boxed());
            changes.push(stream.device_index.watch().map(|_| ()).boxed());
        }
        let mut changes = select_all(changes);

        loop {
            if changes.next().await.is_none() {
                return;
            }
            publish(usage(audio));
            if !same_streams(&streams, &audio.recording_streams.get()) {
                break;
            }
        }
    }
}

fn same_streams(a: &[Arc<AudioStream>], b: &[Arc<AudioStream>]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| Arc::ptr_eq(a, b))
}

fn usage(audio: &AudioService) -> SensorUsage {
    let monitors: Vec<u32> = audio
        .input_devices
        .get()
        .iter()
        .filter(|device| device.is_monitor.get())
        .map(|device| device.key.index)
        .collect();

    let recording: Vec<Arc<AudioStream>> = audio
        .recording_streams
        .get()
        .into_iter()
        .filter(|s| records_microphone(s.corked.get(), s.device_index.get(), &monitors))
        .collect();

    SensorUsage::new(
        !recording.is_empty(),
        recording.iter().map(|stream| {
            stream
                .application_name
                .get()
                .or_else(|| stream.binary.get())
                .unwrap_or_else(|| stream.name.get())
        }),
    )
}

/// Monitor sources carry what the speakers are playing, so recording one (as
/// audio visualizers do) isn't microphone use.
fn records_microphone(corked: bool, device: u32, monitors: &[u32]) -> bool {
    !corked && device != NO_DEVICE && !monitors.contains(&device)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_running_streams_on_real_inputs_count() {
        let monitors = [7];
        assert!(records_microphone(false, 3, &monitors));
        assert!(!records_microphone(true, 3, &monitors));
        assert!(!records_microphone(false, 7, &monitors));
        assert!(!records_microphone(false, NO_DEVICE, &monitors));
    }
}
