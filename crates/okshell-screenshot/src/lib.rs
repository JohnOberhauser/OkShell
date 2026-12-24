mod audio_mix;
mod capture;
mod color_picker;
mod common;
pub mod record;
mod selectors;
mod utils;

pub use audio_mix::AUDIO_MIX_SINK_NAME;
pub use capture::{CaptureBackend, ScreenshotResult};
pub use color_picker::pick_color;
pub use common::ScreenshotError;
pub use selectors::area_selector::select_region;

use crate::common::*;
use crate::record::{RecordHandle, RecordResult, WfRecorderArgs, start_recording};
use crate::utils::{query_outputs, screenshot_path};
use gtk4::glib;
use image::ImageEncoder;
use selectors::area_selector::RegionSelection;
use selectors::{monitor_selector, window_selector};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

/// Minimum wait between a selection overlay closing and the capture, so the
/// compositor has drawn a frame without it. Hyprland fades layers out (about
/// 140ms with the default `fadeLayersOut`), and capturing sooner can catch the
/// overlay's border mid-fade.
const SELECTOR_SETTLE: Duration = Duration::from_millis(200);

/// The most recent area picked with `CaptureArea::SelectRegion`, kept in memory
/// so `CaptureArea::LastRegion` can capture it again without re-selecting.
static LAST_REGION: Mutex<Option<RegionSelection>> = Mutex::new(None);

fn remember_region(region: &RegionSelection) {
    if let Ok(mut last) = LAST_REGION.lock() {
        *last = Some(region.clone());
    }
}

fn last_region() -> Option<RegionSelection> {
    LAST_REGION.lock().ok().and_then(|last| last.clone())
}

/// Whether an area has been selected this session, so `CaptureArea::LastRegion` can be used.
pub fn has_last_region() -> bool {
    last_region().is_some()
}

#[derive(Debug, Clone)]
pub enum CaptureArea {
    All,
    SelectRegion,
    SelectMonitor,
    SelectWindow,
    /// The area picked by the last `SelectRegion` screenshot. Fails if there is none.
    LastRegion,
}

#[derive(Debug, Clone)]
pub enum OutputTarget {
    FileAndClipboard,
    File,
    Clipboard,
}

#[derive(Debug, Clone)]
pub struct ScreenshotRequest {
    pub area: CaptureArea,
    pub target: OutputTarget,
    /// Draw the mouse pointer into the screenshot.
    pub include_cursor: bool,
    /// Folder to save into when `target` includes a file. Created if missing.
    pub save_dir: PathBuf,
}

/// File type for screen recordings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RecordFormat {
    #[default]
    Mp4,
    /// Recorded as MP4, then converted with the `ffmpeg` CLI. No audio.
    Gif,
}

#[derive(Debug, Clone)]
pub struct ScreenRecordRequest {
    pub area: CaptureArea,
    /// Audio sources to record (PulseAudio/PipeWire source names). Empty for
    /// none; more than one are mixed into a single track.
    pub audio: Vec<String>,
    pub format: RecordFormat,
    /// Folder to save into. Created if missing.
    pub save_dir: PathBuf,
}

#[derive(Debug, Clone)]
pub enum ScreenSelectAreaRequest {
    SelectRegion,
    SelectMonitor {
        auto_select_when_only_one_monitor: bool,
    },
}

#[derive(Debug, Clone)]
pub enum ScreenSelection {
    Region(RegionSelection),
    Monitor(String),
    Workspace(String),
}

pub fn select_screen<F>(request: ScreenSelectAreaRequest, on_done: F)
where
    F: FnOnce(Result<ScreenSelection>) + Send + 'static,
{
    match request {
        ScreenSelectAreaRequest::SelectRegion => {
            let outputs = match query_outputs() {
                Ok(o) => o,
                Err(e) => return on_done(Err(e)),
            };
            select_region(&outputs, move |region_result| {
                on_done(region_result.map(ScreenSelection::Region));
            });
        }
        ScreenSelectAreaRequest::SelectMonitor {
            auto_select_when_only_one_monitor,
        } => {
            let outputs = match query_outputs() {
                Ok(o) => o,
                Err(e) => return on_done(Err(e)),
            };
            if outputs.len() == 1 && auto_select_when_only_one_monitor {
                on_done(Ok(ScreenSelection::Monitor(outputs[0].name.clone())));
            } else {
                monitor_selector::select_monitor(&outputs, move |monitor_result| {
                    on_done(monitor_result.map(ScreenSelection::Monitor));
                });
            }
        }
    }
}

pub fn record_screen<S, D>(request: ScreenRecordRequest, delay: Duration, on_started: S, on_done: D)
where
    S: FnOnce(anyhow::Result<RecordHandle>) + Send + 'static,
    D: FnOnce(anyhow::Result<RecordResult>) + Send + 'static,
{
    // After a selection overlay closes, give the compositor time to stop drawing it.
    let settle = delay.max(SELECTOR_SETTLE);
    match request.area {
        CaptureArea::SelectRegion => {
            let outputs = match query_outputs() {
                Ok(o) => o,
                Err(e) => return on_started(Err(e.into())),
            };
            select_region(&outputs, move |region_result| match region_result {
                Ok(region) => {
                    let args = WfRecorderArgs::Region {
                        x: region.x,
                        y: region.y,
                        width: region.width,
                        height: region.height,
                    };
                    on_started(Ok(start_recording(
                        request.audio,
                        request.format,
                        request.save_dir.clone(),
                        args,
                        settle,
                        on_done,
                    )));
                }
                Err(e) => on_started(Err(e.into())),
            });
        }
        CaptureArea::LastRegion => match last_region() {
            Some(region) => {
                let args = WfRecorderArgs::Region {
                    x: region.x,
                    y: region.y,
                    width: region.width,
                    height: region.height,
                };
                on_started(Ok(start_recording(
                    request.audio,
                    request.format,
                    request.save_dir.clone(),
                    args,
                    settle,
                    on_done,
                )));
            }
            None => on_started(Err(ScreenshotError::NoLastRegion.into())),
        },
        CaptureArea::SelectMonitor => {
            let outputs = match query_outputs() {
                Ok(o) => o,
                Err(e) => return on_started(Err(e.into())),
            };
            monitor_selector::select_monitor(
                &outputs,
                move |monitor_result| match monitor_result {
                    Ok(name) => {
                        let args = WfRecorderArgs::Monitor { name };
                        on_started(Ok(start_recording(
                            request.audio,
                            request.format,
                            request.save_dir.clone(),
                            args,
                            settle,
                            on_done,
                        )));
                    }
                    Err(e) => on_started(Err(e.into())),
                },
            );
        }
        CaptureArea::SelectWindow => {
            let outputs = match query_outputs() {
                Ok(o) => o,
                Err(e) => return on_started(Err(e.into())),
            };
            window_selector::select_window(&outputs, move |window_result| match window_result {
                Ok(win) => {
                    let args = WfRecorderArgs::Window {
                        x: win.x,
                        y: win.y,
                        width: win.width,
                        height: win.height,
                    };
                    on_started(Ok(start_recording(
                        request.audio,
                        request.format,
                        request.save_dir.clone(),
                        args,
                        settle,
                        on_done,
                    )));
                }
                Err(e) => on_started(Err(e.into())),
            });
        }
        CaptureArea::All => {
            let outputs = match query_outputs() {
                Ok(o) => o,
                Err(e) => return on_started(Err(e.into())),
            };
            if outputs.len() > 1 {
                monitor_selector::select_monitor(&outputs, move |monitor_result| {
                    match monitor_result {
                        Ok(name) => {
                            let args = WfRecorderArgs::Monitor { name };
                            on_started(Ok(start_recording(
                                request.audio,
                                request.format,
                                request.save_dir.clone(),
                                args,
                                settle,
                                on_done,
                            )));
                        }
                        Err(e) => on_started(Err(e.into())),
                    }
                });
            } else {
                // No overlay on this path; the caller's delay covers the menu closing.
                on_started(Ok(start_recording(
                    request.audio,
                    request.format,
                    request.save_dir,
                    WfRecorderArgs::All,
                    delay,
                    on_done,
                )));
            }
        }
    }
}

pub fn take_screenshot<F>(request: ScreenshotRequest, delay: Duration, on_done: F)
where
    F: FnOnce(Result<ScreenshotResult>) + Send + 'static,
{
    let cursor = request.include_cursor;
    let save = SaveTo {
        target: request.target,
        dir: request.save_dir,
    };
    match request.area {
        CaptureArea::SelectRegion => {
            let outputs = match query_outputs() {
                Ok(o) => o,
                Err(e) => return on_done(Err(e)),
            };
            let target = save.clone();
            select_region(&outputs, move |region_result| match region_result {
                Ok(region) => {
                    remember_region(&region);
                    capture_and_finish_async(
                        move || {
                            CaptureBackend::new()?
                                .with_cursor(cursor)
                                .capture_region(&region)
                        },
                        target,
                        delay.max(SELECTOR_SETTLE),
                        on_done,
                    )
                }
                Err(e) => on_done(Err(e)),
            });
        }
        CaptureArea::LastRegion => match last_region() {
            Some(region) => capture_and_finish_async(
                move || {
                    CaptureBackend::new()?
                        .with_cursor(cursor)
                        .capture_region(&region)
                },
                save,
                delay,
                on_done,
            ),
            None => on_done(Err(ScreenshotError::NoLastRegion)),
        },
        CaptureArea::SelectMonitor => {
            let outputs = match query_outputs() {
                Ok(o) => o,
                Err(e) => return on_done(Err(e)),
            };
            let target = save.clone();
            monitor_selector::select_monitor(
                &outputs,
                move |monitor_result| match monitor_result {
                    Ok(name) => capture_and_finish_async(
                        move || {
                            CaptureBackend::new()?
                                .with_cursor(cursor)
                                .capture_output(&name)
                        },
                        target,
                        delay.max(SELECTOR_SETTLE),
                        on_done,
                    ),
                    Err(e) => on_done(Err(e)),
                },
            );
        }
        CaptureArea::SelectWindow => {
            let outputs = match query_outputs() {
                Ok(o) => o,
                Err(e) => return on_done(Err(e)),
            };
            let target = save.clone();
            window_selector::select_window(&outputs, move |window_result| match window_result {
                Ok(win) => capture_and_finish_async(
                    move || {
                        CaptureBackend::new()?
                            .with_cursor(cursor)
                            .capture_window(&win)
                    },
                    target,
                    delay.max(SELECTOR_SETTLE),
                    on_done,
                ),
                Err(e) => on_done(Err(e)),
            });
        }
        CaptureArea::All => {
            capture_and_finish_async(
                move || CaptureBackend::new()?.with_cursor(cursor).capture_all(),
                save,
                delay,
                on_done,
            );
        }
    }
}

/// What to do with a captured image: where it goes, and the folder for files.
#[derive(Debug, Clone)]
struct SaveTo {
    target: OutputTarget,
    dir: PathBuf,
}

fn capture_and_finish_async<C, F>(capture: C, target: SaveTo, delay: Duration, on_done: F)
where
    C: FnOnce() -> Result<image::RgbaImage> + Send + 'static,
    F: FnOnce(Result<ScreenshotResult>) + Send + 'static,
{
    std::thread::spawn(move || {
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
        let result = capture().and_then(|image| finish_capture(image, &target));
        glib::idle_add_once(move || {
            on_done(result);
        });
    });
}

fn finish_capture(image: image::RgbaImage, save: &SaveTo) -> Result<ScreenshotResult> {
    match save.target {
        OutputTarget::FileAndClipboard => {
            let path = screenshot_path(&save.dir);
            save_to_file(&image, &path)?;
            copy_to_clipboard(&image)?;
            Ok(ScreenshotResult {
                saved_path: Some(path),
                in_clipboard: true,
            })
        }
        OutputTarget::File => {
            let path = screenshot_path(&save.dir);
            save_to_file(&image, &path)?;
            Ok(ScreenshotResult {
                saved_path: Some(path),
                in_clipboard: false,
            })
        }
        OutputTarget::Clipboard => {
            copy_to_clipboard(&image)?;
            Ok(ScreenshotResult {
                saved_path: None,
                in_clipboard: true,
            })
        }
    }
}

fn save_to_file(image: &image::RgbaImage, path: &PathBuf) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let file = std::fs::File::create(path)?;
    let writer = std::io::BufWriter::new(file);

    let encoder = image::codecs::png::PngEncoder::new_with_quality(
        writer,
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::Sub,
    );

    encoder
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| ScreenshotError::EncodingFailed(e.to_string()))
}

fn copy_to_clipboard(image: &image::RgbaImage) -> Result<()> {
    let mut png_data: Vec<u8> = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new_with_quality(
        &mut png_data,
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::Sub,
    );
    encoder
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e: image::ImageError| ScreenshotError::EncodingFailed(e.to_string()))?;

    use std::process::{Command, Stdio};
    let mut child = Command::new("wl-copy")
        .arg("--type")
        .arg("image/png")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| ScreenshotError::ClipboardFailed(format!("failed to spawn wl-copy: {e}")))?;

    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        stdin
            .write_all(&png_data)
            .map_err(|e| ScreenshotError::ClipboardFailed(e.to_string()))?;
    }

    let status = child
        .wait()
        .map_err(|e| ScreenshotError::ClipboardFailed(e.to_string()))?;

    if !status.success() {
        return Err(ScreenshotError::ClipboardFailed(
            "wl-copy exited with non-zero status".into(),
        ));
    }

    Ok(())
}
