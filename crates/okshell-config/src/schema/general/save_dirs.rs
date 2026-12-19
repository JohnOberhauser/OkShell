//! Where screenshots and screen recordings are saved.

use super::General;
use std::path::PathBuf;

/// `~/Pictures/Screenshots` (XDG pictures dir), or `/tmp/Screenshots` without one.
pub fn default_screenshot_dir() -> PathBuf {
    dirs::picture_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("Screenshots")
}

/// `~/Videos/ScreenRecordings` (XDG videos dir), or `/tmp/ScreenRecordings` without one.
pub fn default_screen_recording_dir() -> PathBuf {
    dirs::video_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("ScreenRecordings")
}

impl General {
    /// The folder screenshots are saved to: the configured one, or the default.
    pub fn screenshot_dir(&self) -> PathBuf {
        resolve(self.screenshot_directory.as_deref(), default_screenshot_dir)
    }

    /// The folder screen recordings are saved to: the configured one, or the default.
    pub fn screen_recording_dir(&self) -> PathBuf {
        resolve(
            self.screen_recording_directory.as_deref(),
            default_screen_recording_dir,
        )
    }
}

/// An unset or blank setting means the default; a leading `~` means the home folder.
fn resolve(configured: Option<&str>, default: fn() -> PathBuf) -> PathBuf {
    match configured.map(str::trim) {
        None | Some("") => default(),
        Some(dir) => match (dir.strip_prefix('~'), dirs::home_dir()) {
            (Some(rest), Some(home)) if rest.is_empty() || rest.starts_with('/') => {
                home.join(rest.trim_start_matches('/'))
            }
            _ => PathBuf::from(dir),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_or_blank_uses_default() {
        assert_eq!(
            resolve(None, default_screenshot_dir),
            default_screenshot_dir()
        );
        assert_eq!(
            resolve(Some("  "), default_screenshot_dir),
            default_screenshot_dir()
        );
    }

    #[test]
    fn expands_home_and_keeps_absolute_paths() {
        let home = dirs::home_dir().expect("home dir");
        assert_eq!(
            resolve(Some("~/Shots"), default_screenshot_dir),
            home.join("Shots")
        );
        assert_eq!(resolve(Some("~"), default_screenshot_dir), home);
        assert_eq!(
            resolve(Some("/data/shots"), default_screenshot_dir),
            PathBuf::from("/data/shots")
        );
        // "~user" is not expanded.
        assert_eq!(
            resolve(Some("~bob/x"), default_screenshot_dir),
            PathBuf::from("~bob/x")
        );
    }
}
