//! Reads animated images and videos by running `ffmpeg`.
//!
//! Decoding happens in a separate process, so whatever memory the decoder uses is
//! gone once that process ends.

use crate::lut::HALD8_DIM;
use image::RgbImage;
use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};
use tracing::warn;

/// Frames per second above this are dropped.
const MAX_FPS: u32 = 60;

/// ffmpeg uses a thread per core otherwise, each with its own set of frames.
const DECODER_THREADS: &str = "4";

/// Enough for scaling. Same reason as for [`DECODER_THREADS`].
const PLAYBACK_FILTER_THREADS: &str = "2";

/// Whether `path` is an animated image or a video, going by its extension.
pub fn is_video_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_lowercase().as_str(),
                "gif" | "mp4" | "m4v" | "mkv" | "webm" | "mov" | "avi"
            )
        })
}

/// Saves the first frame of `video` as a PNG at `dest`. Blocks until it's done.
pub fn save_first_frame(video: &Path, dest: &Path) -> bool {
    let matrix = input_matrix(video);
    let mut cmd = ffmpeg(PLAYBACK_FILTER_THREADS);
    cmd.arg("-i").arg(file_url(video));
    cmd.args(["-map", "0:v:0", "-frames:v", "1", "-vf"]);
    cmd.arg(format!(
        "scale=w='max(1,round(iw*sar))':h=ih:in_color_matrix={matrix},setsar=1,format=rgb24"
    ));
    cmd.args(["-c:v", "png", "-compression_level", "1"]);
    cmd.args(["-f", "image2", "-update", "1", "-y"]);
    cmd.arg(file_url(dest));
    match cmd.stdin(Stdio::null()).stdout(Stdio::null()).status() {
        Ok(status) if status.success() => true,
        result => {
            warn!("ffmpeg can't read {}: {result:?}", video.display());
            false
        }
    }
}

/// The first frame of `video`, scaled to `height`. Blocks until it's decoded.
pub fn thumbnail(video: &Path, height: u32) -> Option<RgbImage> {
    let mut cmd = ffmpeg(PLAYBACK_FILTER_THREADS);
    cmd.arg("-i").arg(file_url(video));
    cmd.args(["-map", "0:v:0", "-frames:v", "1", "-vf"]);
    cmd.arg(format!(
        "scale=w='max(1,round(iw*sar*{height}/ih))':h={height},setsar=1,format=rgb24"
    ));
    cmd.args(["-c:v", "png", "-f", "image2pipe", "pipe:1"]);
    let output = cmd.stdin(Stdio::null()).output().ok()?;
    Some(image::load_from_memory(&output.stdout).ok()?.into_rgb8())
}

/// A command that plays `video` in an endless loop, writing the frames to stdout as
/// a YUV4MPEG2 stream: 4:2:0, limited range, BT.709, and a constant frame rate.
///
/// Frames larger than needed to cover `max_size` are scaled down. With `recolor`,
/// a CLUT from [`crate::lut::theme_hald_clut`] has to be written to stdin. That is
/// slow for large videos, see [`recolor_command`].
///
/// ffmpeg waits while nobody reads the frames and exits when stdout is closed.
pub fn play_command(video: &Path, max_size: (u32, u32), recolor: bool) -> Command {
    let mut cmd = ffmpeg(PLAYBACK_FILTER_THREADS);
    cmd.args(["-stream_loop", "-1"]);
    add_input_and_filters(&mut cmd, video, max_size, recolor);
    cmd.args(["-f", "yuv4mpegpipe", "pipe:1"]);
    cmd
}

/// A command that writes a recolored copy of `video` to stdout, for playing it with
/// [`play_command`] without having to recolor it again. A CLUT from
/// [`crate::lut::theme_hald_clut`] has to be written to stdin.
///
/// The output goes through a pipe so that ffmpeg stops if this process dies.
pub fn recolor_command(video: &Path, max_size: (u32, u32)) -> Command {
    // Half of the cores, so that the rest of the system stays responsive.
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    let threads = (cores / 2).clamp(1, 8).to_string();

    let mut cmd = ffmpeg(&threads);
    add_input_and_filters(&mut cmd, video, max_size, true);
    cmd.args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "16"]);
    // Makes the file larger, but takes less CPU time to play.
    cmd.args(["-tune", "fastdecode", "-threads", &threads]);
    cmd.args(["-f", "matroska", "pipe:1"]);
    cmd
}

/// Adds everything between the options for the input and those for the output.
fn add_input_and_filters(cmd: &mut Command, video: &Path, max_size: (u32, u32), recolor: bool) {
    let matrix = input_matrix(video);
    let (max_width, max_height) = max_size;
    let factor = format!("min(1,max({max_width}/(iw*sar),{max_height}/ih))");
    let scale = format!(
        "fps=fps='min(source_fps,{MAX_FPS})',\
         scale=w='max(2,trunc(iw*sar*{factor}/2)*2)':h='max(2,trunc(ih*{factor}/2)*2)'\
         :in_color_matrix={matrix}"
    );
    const TO_YUV: &str = "out_color_matrix=bt709:out_range=limited,setsar=1,format=yuv420p";

    cmd.arg("-i").arg(file_url(video));
    let filter = if recolor {
        cmd.args(["-f", "rawvideo", "-pix_fmt", "rgb24"]);
        cmd.args(["-video_size", &format!("{HALD8_DIM}x{HALD8_DIM}")]);
        cmd.args(["-i", "pipe:0"]);
        cmd.stdin(Stdio::piped());
        // With planar RGB (gbrp), haldclut mixes up the colors.
        format!(
            "[0:v:0]{scale},format=rgb24[video];[1:v]format=rgb24[clut];\
             [video][clut]haldclut=clut=first,scale={TO_YUV}[out]"
        )
    } else {
        cmd.stdin(Stdio::null());
        format!("[0:v:0]{scale}:{TO_YUV}[out]")
    };
    cmd.args(["-filter_complex", &filter, "-map", "[out]"]);
    cmd.stdout(Stdio::piped());
}

fn ffmpeg(filter_threads: &str) -> Command {
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-nostdin", "-loglevel", "fatal"]);
    cmd.args(["-filter_complex_threads", filter_threads]);
    cmd.args(["-filter_threads", filter_threads]);
    cmd.args(["-threads", DECODER_THREADS]);
    cmd
}

/// `path` in a form that ffmpeg never takes for an option or another protocol.
fn file_url(path: &Path) -> OsString {
    let mut url = OsString::from("file:");
    url.push(path);
    url
}

/// The YUV matrix to read `video` with, as a value for the `scale` filter.
///
/// Many videos don't say which one they use. ffmpeg then assumes BT.601, but HD
/// videos are nearly always BT.709, so their colors would be slightly off.
fn input_matrix(video: &Path) -> &'static str {
    let output = Command::new("ffprobe")
        .args(["-loglevel", "fatal", "-select_streams", "v:0"])
        .args(["-show_entries", "stream=height,color_space"])
        .args(["-of", "default=noprint_wrappers=1"])
        .arg(file_url(video))
        .stdin(Stdio::null())
        .output();
    match output {
        Ok(output) => matrix_from_probe(&String::from_utf8_lossy(&output.stdout)),
        Err(_) => "auto",
    }
}

fn matrix_from_probe(probe: &str) -> &'static str {
    let value = |key: &str| {
        probe
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(k, _)| *k == key)
            .map(|(_, value)| value.trim())
    };
    let tagged = value("color_space").is_some_and(|space| space != "unknown");
    let height: u32 = value("height").and_then(|h| h.parse().ok()).unwrap_or(0);
    if !tagged && height >= 720 {
        "bt709"
    } else {
        "auto"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn videos_are_recognized_by_extension() {
        assert!(is_video_file(Path::new("/a/b.mp4")));
        assert!(is_video_file(Path::new("/a/b.GIF")));
        assert!(!is_video_file(Path::new("/a/b.png")));
        assert!(!is_video_file(Path::new("/a/mp4")));
    }

    #[test]
    fn only_untagged_hd_video_is_assumed_to_be_bt709() {
        assert_eq!(
            matrix_from_probe("height=1080\ncolor_space=unknown\n"),
            "bt709"
        );
        assert_eq!(
            matrix_from_probe("height=480\ncolor_space=unknown\n"),
            "auto"
        );
        assert_eq!(
            matrix_from_probe("height=1080\ncolor_space=smpte170m\n"),
            "auto"
        );
        assert_eq!(matrix_from_probe(""), "auto");
    }

    /// Needs ffmpeg, so it isn't part of the normal test run.
    #[test]
    #[ignore = "runs ffmpeg"]
    fn thumbnails_have_the_given_height() {
        let video = std::env::temp_dir().join(format!("okshell-test-{}.gif", std::process::id()));
        let status = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-y", "-f", "lavfi"])
            .args(["-i", "color=red:s=64x32:d=1:r=5"])
            .arg(&video)
            .status();
        assert!(status.unwrap().success());
        let image = thumbnail(&video, 16);
        std::fs::remove_file(&video).ok();

        let image = image.unwrap();
        assert_eq!(image.dimensions(), (32, 16));
        assert!(image.get_pixel(5, 5).0[0] > 200);
    }

    /// Needs ffmpeg, so it isn't part of the normal test run.
    #[test]
    #[ignore = "runs ffmpeg"]
    fn recoloring_with_a_clut_that_changes_nothing_keeps_the_colors() {
        use std::io::{BufRead, BufReader, Read, Write};

        let video = std::env::temp_dir().join(format!("okshell-clut-{}.mkv", std::process::id()));
        // Unlike testsrc2, this only has colors that exist in RGB.
        let status = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-y", "-f", "lavfi"])
            .args(["-i", "testsrc=s=1280x720:d=1:r=5", "-c:v", "ffv1"])
            .args(["-pix_fmt", "yuv420p"])
            .arg(&video)
            .status();
        assert!(status.unwrap().success());

        let theme = okshell_config::schema::theme::Themes::CatppuccinMocha;
        let clut = crate::lut::theme_hald_clut(&theme, 0.0).unwrap();
        let first_frame = |recolor: bool| {
            let mut process = play_command(&video, (640, 360), recolor).spawn().unwrap();
            if let Some(mut stdin) = process.stdin.take() {
                stdin.write_all(&clut).unwrap();
            }
            let mut stdout = BufReader::new(process.stdout.take().unwrap());
            // The lines before the pixels, which may differ.
            for _ in 0..2 {
                stdout.read_until(b'\n', &mut Vec::new()).unwrap();
            }
            let mut bytes = vec![0; 640 * 360 * 3 / 2];
            stdout.read_exact(&mut bytes).unwrap();
            process.kill().unwrap();
            process.wait().unwrap();
            bytes
        };
        let (plain, recolored) = (first_frame(false), first_frame(true));
        std::fs::remove_file(&video).ok();

        let difference: u64 = plain
            .iter()
            .zip(&recolored)
            .map(|(a, b)| u64::from(a.abs_diff(*b)))
            .sum();
        let mean = difference as f64 / plain.len() as f64;
        assert!(mean < 3.0, "mean difference is {mean}");
    }
}
