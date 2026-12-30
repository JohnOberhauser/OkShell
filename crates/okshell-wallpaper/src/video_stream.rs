//! Decodes a video in an `ffmpeg` process and hands over its frames.
//!
//! Memory use is bounded whatever happens to the frames: they are stored in at most
//! [`MAX_BUFFERS`] buffers, which are used again once a frame is dropped. If frames
//! are not dropped or not received, decoding waits.

use crate::filtered_copy::{FilteredCopy, MAX_CACHE_SIZE};
use okshell_cache::wallpaper::{WallpaperVideo, filtered_videos_dir};
use okshell_image::video::{play_command, recolor_command};
use relm4::gtk::glib;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdout, Command};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::sync::mpsc as async_mpsc;
use tracing::warn;

/// Frames to decode ahead.
const QUEUED_FRAMES: usize = 2;

/// Buffers are only allocated when needed, which is usually around 5. Each window
/// that isn't being redrawn can hold on to another frame.
const MAX_BUFFERS: usize = 12;

/// How often a decoder that ran out of buffers checks if it should stop.
const STOP_CHECK_INTERVAL: Duration = Duration::from_millis(500);

/// How long to wait before making a recolored copy.
const COPY_DELAY: Duration = Duration::from_millis(300);

/// A planar YUV 4:2:0 image without padding: the Y plane, then U, then V.
#[derive(Debug)]
pub(crate) struct Frame {
    pub width: usize,
    pub height: usize,
    /// How long to show it.
    pub duration: Duration,
    pub bytes: glib::Bytes,
}

/// A playing video. Dropping it ends the `ffmpeg` process.
#[derive(Debug)]
pub(crate) struct VideoStream {
    decoder: Arc<Mutex<Decoder>>,
}

#[derive(Debug, Default)]
struct Decoder {
    stopped: bool,
    process: Option<Child>,
}

fn lock(decoder: &Mutex<Decoder>) -> MutexGuard<'_, Decoder> {
    decoder.lock().unwrap_or_else(PoisonError::into_inner)
}

impl VideoStream {
    /// Starts to play `video` in a loop. The receiver gets the frames until the
    /// stream is dropped or can't be decoded.
    pub fn start(
        video: Arc<WallpaperVideo>,
        max_size: (u32, u32),
    ) -> (Self, async_mpsc::Receiver<Frame>) {
        let (sender, receiver) = async_mpsc::channel(QUEUED_FRAMES);
        let decoder = Arc::new(Mutex::new(Decoder::default()));

        let thread_decoder = decoder.clone();
        std::thread::spawn(move || {
            let copies = filtered_videos_dir();
            let result = play(&video, max_size, &copies, &thread_decoder, &sender);

            if !lock(&thread_decoder).stopped {
                let reason = result.err().map_or("it ended".into(), |e| e.to_string());
                warn!("stopped playing {}: {reason}", video.path.display());
            }
        });

        (Self { decoder }, receiver)
    }
}

impl Drop for VideoStream {
    fn drop(&mut self) {
        let mut decoder = lock(&self.decoder);
        decoder.stopped = true;
        // This also ends a read that the decoder thread is waiting for.
        if let Some(process) = &mut decoder.process {
            process.kill().ok();
        }
    }
}

/// Runs until the stream is dropped, which may show up as an error.
///
/// Recoloring takes much longer than decoding, so a video with a CLUT is recolored
/// only once, into a file in `copies`.
fn play(
    video: &WallpaperVideo,
    max_size: (u32, u32),
    copies: &Path,
    decoder: &Mutex<Decoder>,
    sender: &async_mpsc::Sender<Frame>,
) -> io::Result<()> {
    let Some(clut) = &video.clut else {
        return decode(&video.path, None, max_size, decoder, sender);
    };
    let copy = FilteredCopy::new(copies, &video.path, clut, max_size)?;
    if !copy.use_existing() {
        let saved = save_copy(&copy, &video.path, clut, max_size, decoder);
        if lock(decoder).stopped {
            return Ok(());
        }
        if let Err(e) = saved {
            warn!("can't save a tinted copy, so playback may be slow: {e}");
            return decode(&video.path, Some(clut), max_size, decoder, sender);
        }
    }
    let result = decode(copy.path(), None, max_size, decoder, sender);
    if result.is_err() && !lock(decoder).stopped {
        // It may be damaged. The next time, a new one is made.
        copy.remove();
    }
    result
}

/// Runs until the copy is complete or the stream is dropped.
fn save_copy(
    copy: &FilteredCopy,
    video: &Path,
    clut: &[u8],
    max_size: (u32, u32),
    decoder: &Mutex<Decoder>,
) -> io::Result<()> {
    // The filter may still be changing, for example while its slider is dragged.
    std::thread::sleep(COPY_DELAY);
    if lock(decoder).stopped {
        return Ok(());
    }
    let mut partial = copy.create()?;
    let command = recolor_command(video, max_size);
    let Some(mut process) = RunningProcess::start(command, Some(clut), decoder)? else {
        return Ok(());
    };
    // One byte more than allowed, to notice when there is more.
    let mut output = process.stdout.by_ref().take(MAX_CACHE_SIZE + 1);
    let size = io::copy(&mut output, partial.file())?;
    if size > MAX_CACHE_SIZE {
        return Err(io::Error::other("it would be too large"));
    }
    if !process.finish() {
        return Err(io::Error::other("ffmpeg failed"));
    }
    partial.save()
}

/// An `ffmpeg` process that `VideoStream::drop` can end. It's also ended and cleaned
/// up when this is dropped.
struct RunningProcess<'a> {
    decoder: &'a Mutex<Decoder>,
    stdout: ChildStdout,
}

impl<'a> RunningProcess<'a> {
    /// `None` if the stream was dropped already.
    fn start(
        mut command: Command,
        clut: Option<&[u8]>,
        decoder: &'a Mutex<Decoder>,
    ) -> io::Result<Option<Self>> {
        let (stdin, process) = {
            // Locked until the process is stored, so it can't be missed by `drop`.
            let mut state = lock(decoder);
            if state.stopped {
                return Ok(None);
            }
            let mut child = command.spawn()?;
            let (stdin, stdout) = (child.stdin.take(), child.stdout.take());
            state.process = Some(child);
            let stdout = stdout.ok_or_else(|| io::Error::other("no output from ffmpeg"))?;
            (stdin, Self { decoder, stdout })
        };
        if let (Some(mut stdin), Some(clut)) = (stdin, clut) {
            stdin.write_all(clut)?;
        }
        Ok(Some(process))
    }

    /// Whether the process succeeded. Call this after reading all of its output.
    fn finish(self) -> bool {
        let process = lock(self.decoder).process.take();
        process
            .and_then(|mut process| process.wait().ok())
            .is_some_and(|status| status.success())
    }
}

impl Drop for RunningProcess<'_> {
    fn drop(&mut self) {
        if let Some(mut process) = lock(self.decoder).process.take() {
            process.kill().ok();
            // Without this, the process would stay around as a zombie.
            process.wait().ok();
        }
    }
}

/// Plays the video at `path` until the stream is dropped, recoloring it if there is
/// a `clut`.
fn decode(
    path: &Path,
    clut: Option<&[u8]>,
    max_size: (u32, u32),
    decoder: &Mutex<Decoder>,
    sender: &async_mpsc::Sender<Frame>,
) -> io::Result<()> {
    let command = play_command(path, max_size, clut.is_some());
    let Some(mut process) = RunningProcess::start(command, clut, decoder)? else {
        return Ok(());
    };

    let mut reader = Y4mReader::new(BufReader::new(&mut process.stdout))?;
    let mut pool = BufferPool::new(reader.frame_size());
    loop {
        let Some(mut buffer) = pool.take(|| lock(decoder).stopped) else {
            return Ok(());
        };
        if !reader.read_frame(&mut buffer.data)? {
            return Ok(());
        }
        let frame = Frame {
            width: reader.width,
            height: reader.height,
            duration: reader.frame_duration,
            bytes: glib::Bytes::from_owned(buffer),
        };
        if sender.blocking_send(frame).is_err() {
            return Ok(());
        }
    }
}

// ── Buffers ──────────────────────────────────────────────────────────────────

/// Returns to its pool when dropped, or is freed if the pool is gone.
struct Buffer {
    data: Vec<u8>,
    pool: mpsc::Sender<Vec<u8>>,
}

impl AsRef<[u8]> for Buffer {
    fn as_ref(&self) -> &[u8] {
        &self.data
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.pool.send(std::mem::take(&mut self.data)).ok();
    }
}

struct BufferPool {
    buffer_size: usize,
    allocated: usize,
    sender: mpsc::Sender<Vec<u8>>,
    returned: mpsc::Receiver<Vec<u8>>,
}

impl BufferPool {
    fn new(buffer_size: usize) -> Self {
        let (sender, returned) = mpsc::channel();
        Self {
            buffer_size,
            allocated: 0,
            sender,
            returned,
        }
    }

    /// Waits for a buffer to be returned if all of them are in use. `None` if it
    /// should stop waiting.
    fn take(&mut self, stop: impl Fn() -> bool) -> Option<Buffer> {
        let data = match self.returned.try_recv() {
            Ok(data) => data,
            Err(_) if self.allocated < MAX_BUFFERS => {
                self.allocated += 1;
                vec![0; self.buffer_size]
            }
            Err(_) => loop {
                match self.returned.recv_timeout(STOP_CHECK_INTERVAL) {
                    Ok(data) => break data,
                    Err(RecvTimeoutError::Timeout) if !stop() => {}
                    Err(_) => return None,
                }
            },
        };
        Some(Buffer {
            data,
            pool: self.sender.clone(),
        })
    }
}

// ── YUV4MPEG2 ────────────────────────────────────────────────────────────────

/// Reads the stream made by [`play_command`]: one line that describes the video,
/// then for each frame a line that starts with `FRAME` and the pixels.
struct Y4mReader<R> {
    input: R,
    line: Vec<u8>,
    width: usize,
    height: usize,
    frame_duration: Duration,
}

/// Longest line to accept, in case the input is something else.
const MAX_LINE: u64 = 1024;

impl<R: BufRead> Y4mReader<R> {
    fn new(input: R) -> io::Result<Self> {
        let mut reader = Self {
            input,
            line: Vec::new(),
            width: 0,
            height: 0,
            frame_duration: Duration::ZERO,
        };
        if !reader.read_line()? {
            return Err(invalid("ffmpeg can't decode it"));
        }
        let header = String::from_utf8_lossy(&reader.line).into_owned();
        let (width, height, frame_duration) =
            parse_header(&header).ok_or_else(|| invalid("unexpected output from ffmpeg"))?;
        reader.width = width;
        reader.height = height;
        reader.frame_duration = frame_duration;
        Ok(reader)
    }

    fn frame_size(&self) -> usize {
        let chroma_size = self.width.div_ceil(2) * self.height.div_ceil(2);
        self.width * self.height + 2 * chroma_size
    }

    /// False at the end of the stream. `pixels` must be [`Self::frame_size`] long.
    fn read_frame(&mut self, pixels: &mut [u8]) -> io::Result<bool> {
        if !self.read_line()? {
            return Ok(false);
        }
        if !self.line.starts_with(b"FRAME") {
            return Err(invalid("unexpected output from ffmpeg"));
        }
        self.input.read_exact(pixels)?;
        Ok(true)
    }

    /// False at the end of the stream.
    fn read_line(&mut self) -> io::Result<bool> {
        self.line.clear();
        let mut input = self.input.by_ref().take(MAX_LINE);
        Ok(input.read_until(b'\n', &mut self.line)? > 0)
    }
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn parse_header(header: &str) -> Option<(usize, usize, Duration)> {
    let mut fields = header.trim_end().split(' ');
    if fields.next() != Some("YUV4MPEG2") {
        return None;
    }
    let (mut width, mut height, mut frame_duration) = (0, 0, None);
    for field in fields {
        if let Some(value) = field.strip_prefix('W') {
            width = value.parse().ok()?;
        } else if let Some(value) = field.strip_prefix('H') {
            height = value.parse().ok()?;
        } else if let Some(value) = field.strip_prefix('F') {
            let (frames, seconds) = value.split_once(':')?;
            let fps = frames.parse::<f64>().ok()? / seconds.parse::<f64>().ok()?;
            frame_duration = Duration::try_from_secs_f64(1.0 / fps).ok();
        }
    }
    (width > 0 && height > 0).then_some((width, height, frame_duration?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_frames_until_the_end() {
        let mut stream = b"YUV4MPEG2 W4 H2 F25:1 Ip A1:1 C420jpeg XYSCSS=420JPEG\n".to_vec();
        for value in [1, 2] {
            stream.extend(b"FRAME\n");
            stream.extend([value; 12]);
        }
        let mut reader = Y4mReader::new(&stream[..]).unwrap();
        assert_eq!((reader.width, reader.height), (4, 2));
        assert_eq!(reader.frame_duration, Duration::from_millis(40));
        assert_eq!(reader.frame_size(), 12);

        let mut pixels = [0; 12];
        assert!(reader.read_frame(&mut pixels).unwrap());
        assert_eq!(pixels, [1; 12]);
        assert!(reader.read_frame(&mut pixels).unwrap());
        assert_eq!(pixels, [2; 12]);
        assert!(!reader.read_frame(&mut pixels).unwrap());
    }

    #[test]
    fn rejects_other_streams() {
        assert!(Y4mReader::new(&b""[..]).is_err());
        assert!(Y4mReader::new(&b"RIFF1234"[..]).is_err());
        assert_eq!(parse_header("YUV4MPEG2 W4 H2 F0:0"), None);
        assert_eq!(parse_header("YUV4MPEG2 W4 F25:1"), None);
    }

    #[test]
    fn never_makes_more_buffers_than_allowed() {
        let mut pool = BufferPool::new(8);
        let mut used: Vec<Buffer> = (0..MAX_BUFFERS)
            .map(|_| pool.take(|| true).unwrap())
            .collect();
        assert!(pool.take(|| true).is_none());

        used.pop();
        assert!(pool.take(|| true).is_some());
        assert_eq!(pool.allocated, MAX_BUFFERS);
    }

    fn test_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("okshell-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn test_video(dir: &Path, seconds: u32) -> WallpaperVideo {
        let path = dir.join("video.mkv");
        let status = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i"])
            .arg(format!("testsrc=s=640x360:d={seconds}:r=10"))
            .args(["-c:v", "libx264", "-pix_fmt", "yuv420p"])
            .arg(&path)
            .status();
        assert!(status.unwrap().success());
        let steps = 0..64u32.pow(3);
        // Inverts the colors.
        let clut = steps
            .flat_map(|i| [i % 64, i / 64 % 64, i / 4096])
            .map(|step| 255 - (step * 255 / 63) as u8)
            .collect();
        WallpaperVideo {
            path,
            clut: Some(clut),
        }
    }

    fn files(dir: &Path) -> Vec<std::path::PathBuf> {
        let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
        entries.map(|entry| entry.path()).collect()
    }

    /// Plays `count` frames and returns the average brightness of the first and last.
    fn play_frames(video: &WallpaperVideo, copies: &Path, count: usize) -> (u64, u64) {
        let decoder = Mutex::new(Decoder::default());
        let (sender, mut receiver) = async_mpsc::channel(QUEUED_FRAMES);
        let brightness = |frame: Frame| {
            let y = &frame.bytes[..frame.width * frame.height];
            y.iter().map(|&y| u64::from(y)).sum::<u64>() / y.len() as u64
        };
        std::thread::scope(|scope| {
            scope.spawn(|| play(video, (640, 360), copies, &decoder, &sender));
            let first = brightness(receiver.blocking_recv().unwrap());
            for _ in 2..count {
                receiver.blocking_recv().unwrap();
            }
            let last = brightness(receiver.blocking_recv().unwrap());
            lock(&decoder).stopped = true;
            drop(receiver);
            (first, last)
        })
    }

    #[test]
    #[ignore = "runs ffmpeg"]
    fn plays_a_recolored_copy_that_is_made_only_once() {
        let dir = test_dir("copy");
        let copies = dir.join("copies");
        let video = test_video(&dir, 1);
        let plain = WallpaperVideo {
            path: video.path.clone(),
            clut: None,
        };
        let (plain, _) = play_frames(&plain, &copies, 2);
        assert!(files(&copies).is_empty());

        // More than one loop, so frame 21 is the first one again.
        let (first, last) = play_frames(&video, &copies, 21);
        // In limited range, black is 16 and white is 235.
        assert!(first.abs_diff(16 + 235 - plain) <= 3, "{plain} {first}");
        assert!(first.abs_diff(last) <= 1, "{first} {last}");
        let saved = files(&copies);
        assert_eq!(saved.len(), 1);
        let size = std::fs::metadata(&saved[0]).unwrap().len();
        // Would be replaced if it was made again.
        let marker = std::os::unix::fs::MetadataExt::ino(&std::fs::metadata(&saved[0]).unwrap());

        play_frames(&video, &copies, 2);
        assert_eq!(files(&copies), saved);
        let metadata = std::fs::metadata(&saved[0]).unwrap();
        assert_eq!(metadata.len(), size);
        assert_eq!(std::os::unix::fs::MetadataExt::ino(&metadata), marker);

        // A damaged copy is removed, so that the next time works.
        std::fs::write(&saved[0], b"damaged").unwrap();
        let decoder = Mutex::new(Decoder::default());
        let (sender, _receiver) = async_mpsc::channel(QUEUED_FRAMES);
        assert!(play(&video, (640, 360), &copies, &decoder, &sender).is_err());
        assert!(files(&copies).is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    #[ignore = "runs ffmpeg"]
    fn stopping_while_the_copy_is_made_leaves_nothing_behind() {
        let dir = test_dir("stop");
        let copies = dir.join("copies");
        let video = test_video(&dir, 600);
        let decoder = Arc::new(Mutex::new(Decoder::default()));
        let stream = VideoStream {
            decoder: decoder.clone(),
        };
        let (sender, _receiver) = async_mpsc::channel(QUEUED_FRAMES);
        std::thread::scope(|scope| {
            let thread = scope.spawn(|| play(&video, (640, 360), &copies, &decoder, &sender));
            while files(&copies).is_empty() || lock(&decoder).process.is_none() {
                std::thread::sleep(Duration::from_millis(5));
            }
            std::thread::sleep(Duration::from_millis(100));
            assert!(!thread.is_finished());
            drop(stream);
            thread.join().unwrap().unwrap();
        });
        assert!(files(&copies).is_empty());
        assert!(lock(&decoder).process.is_none());
        std::fs::remove_dir_all(&dir).ok();
    }
}
