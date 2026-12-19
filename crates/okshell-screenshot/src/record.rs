use crate::RecordFormat;
use crate::audio_mix::AudioMix;
use crate::utils::recording_path;
use anyhow::Result;
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct RecordResult {
    pub saved_path: Option<PathBuf>,
}

/// Returned to the caller immediately after recording starts.
/// Call `.stop()` to terminate wf-recorder and trigger `on_done`.
#[derive(Debug, Clone)]
pub struct RecordHandle {
    stopped: Arc<AtomicBool>,
    started_at: Instant,
}

impl RecordHandle {
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
    }

    /// Stop was requested; the recording is finishing up (e.g. converting to GIF).
    pub fn is_stopping(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    /// Time left before recording begins (zero once it has started).
    pub fn time_until_start(&self) -> Duration {
        self.started_at.saturating_duration_since(Instant::now())
    }

    /// How long this recording has been running (zero while still waiting out its delay).
    pub fn elapsed(&self) -> Duration {
        Instant::now().saturating_duration_since(self.started_at)
    }
}

pub(crate) fn start_recording(
    audio: Vec<String>,
    format: RecordFormat,
    save_dir: PathBuf,
    args: WfRecorderArgs,
    delay: Duration,
    on_done: impl FnOnce(Result<RecordResult>) + Send + 'static,
) -> RecordHandle {
    let stopped = Arc::new(AtomicBool::new(false));
    let handle = RecordHandle {
        stopped: stopped.clone(),
        started_at: Instant::now() + delay,
    };
    let starts_at = handle.started_at;

    std::thread::spawn(move || {
        // Wait out the delay; stopping during it cancels without recording anything.
        while Instant::now() < starts_at {
            if stopped.load(Ordering::SeqCst) {
                return on_done(Ok(RecordResult { saved_path: None }));
            }
            std::thread::sleep(
                starts_at
                    .saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(100)),
            );
        }

        let final_path = recording_path(&save_dir);
        // ensure dir exists
        if let Some(parent) = final_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // GIFs are recorded to a temporary MP4 first, then converted.
        let path = match format {
            RecordFormat::Mp4 => final_path.clone(),
            RecordFormat::Gif => std::env::temp_dir().join(
                final_path
                    .file_name()
                    .unwrap_or_else(|| std::ffi::OsStr::new("okshell-record.mp4")),
            ),
        };

        let mut cmd = Command::new("wf-recorder");
        match args {
            WfRecorderArgs::Region {
                x,
                y,
                width,
                height,
            } => {
                cmd.args(["--geometry", &format!("{x},{y} {width}x{height}")]);
            }
            WfRecorderArgs::Monitor { name } => {
                cmd.args(["-o", &name]);
            }
            WfRecorderArgs::Window {
                x,
                y,
                width,
                height,
            } => {
                cmd.args(["--geometry", &format!("{x},{y} {width}x{height}")]);
            }
            WfRecorderArgs::All => {}
        }
        cmd.arg("-f").arg(&path);
        cmd.args(["-c", "libx264"]);
        cmd.args(["-p", "crf=23"]);
        cmd.args(["-p", "preset=fast"]);
        cmd.args(["-x", "yuv420p"]);
        // wf-recorder takes one audio source; several are mixed into one first.
        // `mix` must stay alive until wf-recorder exits.
        let mut mix = None;
        let audio_source = match (format, audio.as_slice()) {
            (RecordFormat::Gif, _) | (_, []) => None, // GIFs have no sound
            (_, [single]) => Some(single.clone()),
            (_, sources) => match AudioMix::new(sources) {
                Ok(m) => {
                    let source = m.source();
                    mix = Some(m);
                    Some(source)
                }
                Err(e) => {
                    eprintln!("audio mix failed ({e:#}); recording only {}", sources[0]);
                    Some(sources[0].clone())
                }
            },
        };
        if let Some(source) = audio_source {
            cmd.arg(format!("--audio={source}"));
        }

        let mut child: Child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => return on_done(Err(e.into())),
        };

        // Poll the stop flag, then kill the child
        loop {
            if stopped.load(Ordering::SeqCst) {
                let pid = Pid::from_raw(child.id() as i32);
                let _ = kill(pid, Signal::SIGINT);
                let _ = child.wait(); // wait for it to finish cleanly
                break;
            }
            if let Ok(Some(_)) = child.try_wait() {
                // process exited on its own
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }

        // Recording is over; remove the temporary audio mix before converting.
        drop(mix);

        let saved_path = match format {
            RecordFormat::Mp4 => path,
            RecordFormat::Gif => finish_gif(&path, &final_path.with_extension("gif"), &final_path),
        };

        on_done(Ok(RecordResult {
            saved_path: Some(saved_path),
        }));
    });

    handle
}

/// Convert the temporary MP4 at `mp4` to a GIF at `gif` and delete the MP4.
/// If conversion fails (e.g. `ffmpeg` is missing), move the MP4 to `fallback`
/// instead so the recording is not lost. Returns the path that was saved.
fn finish_gif(mp4: &Path, gif: &Path, fallback: &Path) -> PathBuf {
    // Two-pass palette for good colours; 15 fps and at most 1280px wide keep the size sane.
    let status = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-i"])
        .arg(mp4)
        .args([
            "-vf",
            "fps=15,scale='min(iw,1280)':-2:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse",
        ])
        .arg(gif)
        .status();

    match status {
        Ok(s) if s.success() => {
            let _ = std::fs::remove_file(mp4);
            gif.to_path_buf()
        }
        result => {
            eprintln!("GIF conversion failed ({result:?}); keeping the MP4 instead");
            let _ = std::fs::remove_file(gif);
            // rename fails across filesystems (e.g. /tmp on tmpfs), so fall back to copy.
            if std::fs::rename(mp4, fallback).is_err() && std::fs::copy(mp4, fallback).is_ok() {
                let _ = std::fs::remove_file(mp4);
            }
            fallback.to_path_buf()
        }
    }
}

pub(crate) enum WfRecorderArgs {
    Region {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    },
    Monitor {
        name: String,
    },
    Window {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    },
    All,
}
