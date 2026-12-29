//! Tracks whether the microphone, camera or screen is being captured, and by
//! what. Started once and shared, so several bars don't each run a watcher.

mod camera;
mod microphone;
mod screen;
mod viewers;

use crate::compositor::CompositorService;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::watch;
use tokio_stream::wrappers::WatchStream;
use tracing::warn;
use wayle_audio::AudioService;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivacyState {
    pub microphone: SensorUsage,
    pub camera: SensorUsage,
    pub screen: SensorUsage,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SensorUsage {
    pub active: bool,
    /// Who is using it, sorted and without duplicates. Can be empty while
    /// active, when the name isn't known.
    pub names: Vec<String>,
    /// For the screen, the outputs and windows being captured. Like `names`,
    /// this can be empty while active.
    pub captured: Vec<String>,
}

impl SensorUsage {
    fn new(active: bool, names: impl IntoIterator<Item = String>) -> Self {
        Self {
            active,
            names: tidy(names),
            captured: Vec::new(),
        }
    }

    fn capturing(mut self, captured: impl IntoIterator<Item = String>) -> Self {
        self.captured = tidy(captured);
        self
    }
}

fn tidy(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut names: Vec<String> = names.into_iter().filter(|n| !n.is_empty()).collect();
    names.sort();
    names.dedup();
    names
}

pub struct PrivacyService {
    state: watch::Sender<PrivacyState>,
}

impl PrivacyService {
    pub(crate) fn start(audio: Arc<AudioService>, compositor: Arc<CompositorService>) -> Arc<Self> {
        let service = Arc::new(Self {
            state: watch::Sender::new(PrivacyState::default()),
        });

        let this = service.clone();
        tokio::spawn(async move {
            microphone::watch(&audio, |usage| this.update(|s| &mut s.microphone, usage)).await;
        });

        let this = service.clone();
        tokio::spawn(async move {
            screen::watch(&compositor, |usage| this.update(|s| &mut s.screen, usage)).await;
        });

        let this = service.clone();
        tokio::spawn(async move {
            let result = camera::watch(Path::new("/dev"), |usage| {
                this.update(|s| &mut s.camera, usage)
            })
            .await;
            if let Err(err) = result {
                warn!(error = %err, "Camera usage can't be watched");
                this.update(|s| &mut s.camera, SensorUsage::default());
            }
        });

        service
    }

    pub fn get(&self) -> PrivacyState {
        self.state.borrow().clone()
    }

    /// Yields the current state immediately, then each change.
    pub fn watch(&self) -> WatchStream<PrivacyState> {
        WatchStream::new(self.state.subscribe())
    }

    fn update(&self, sensor: impl Fn(&mut PrivacyState) -> &mut SensorUsage, usage: SensorUsage) {
        self.state.send_if_modified(|state| {
            let current = sensor(state);
            if *current == usage {
                return false;
            }
            *current = usage;
            true
        });
    }
}
