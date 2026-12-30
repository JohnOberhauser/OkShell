//! Files with recolored copies of animated wallpapers.

use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

/// All copies together are kept below this, in bytes.
pub(crate) const MAX_CACHE_SIZE: u64 = 2 * 1024 * 1024 * 1024;

/// Increase this when copies are made differently, so that old ones aren't used.
const VERSION: u32 = 1;

/// The copy of one video for one CLUT and size. It may not exist yet.
pub(crate) struct FilteredCopy {
    path: PathBuf,
}

impl FilteredCopy {
    /// Fails if `video` doesn't exist.
    pub fn new(dir: &Path, video: &Path, clut: &[u8], max_size: (u32, u32)) -> io::Result<Self> {
        let metadata = fs::metadata(video)?;
        let mut hasher = DefaultHasher::new();
        VERSION.hash(&mut hasher);
        video.hash(&mut hasher);
        // These change if the file is replaced by another video.
        metadata.len().hash(&mut hasher);
        metadata.modified().ok().hash(&mut hasher);
        clut.hash(&mut hasher);
        max_size.hash(&mut hasher);
        let path = dir.join(format!("{:016x}.mkv", hasher.finish()));
        Ok(Self { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether the copy exists. If so, it counts as the most recently used one.
    pub fn use_existing(&self) -> bool {
        let Ok(file) = File::options().append(true).open(&self.path) else {
            return false;
        };
        file.set_modified(SystemTime::now()).ok();
        true
    }

    pub fn remove(&self) {
        fs::remove_file(&self.path).ok();
    }

    /// Starts to write the copy.
    pub fn create(&self) -> io::Result<PartialCopy<'_>> {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);

        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let path = self
            .path
            .with_extension(format!("{}-{id}.part", std::process::id()));
        Ok(PartialCopy {
            file: File::create(&path)?,
            path,
            copy: self,
        })
    }
}

/// A copy that isn't complete. The file is deleted unless it's saved.
pub(crate) struct PartialCopy<'a> {
    file: File,
    path: PathBuf,
    copy: &'a FilteredCopy,
}

impl PartialCopy<'_> {
    pub fn file(&mut self) -> &mut File {
        &mut self.file
    }

    /// Makes the copy available and deletes old ones if there are too many.
    pub fn save(self) -> io::Result<()> {
        fs::rename(&self.path, &self.copy.path)?;
        if let Some(dir) = self.copy.path.parent() {
            delete_least_recently_used(dir, &self.copy.path, MAX_CACHE_SIZE);
        }
        Ok(())
    }
}

impl Drop for PartialCopy<'_> {
    fn drop(&mut self) {
        // Does nothing after `save`, because the file has another name then.
        fs::remove_file(&self.path).ok();
    }
}

/// Deletes files in `dir` until they take up at most `max_size`, but never `keep`.
/// This includes partial copies that were left behind by a crash.
fn delete_least_recently_used(dir: &Path, keep: &Path, max_size: u64) {
    let mut files: Vec<(SystemTime, u64, PathBuf)> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let metadata = entry.metadata().ok().filter(|m| m.is_file())?;
            Some((metadata.modified().ok()?, metadata.len(), entry.path()))
        })
        .collect();
    files.sort();

    let mut total: u64 = files.iter().map(|(_, size, _)| size).sum();
    for (_, size, path) in files {
        if total <= max_size {
            return;
        }
        // One that's playing can be deleted too: ffmpeg has it open already.
        if path != keep && fs::remove_file(&path).is_ok() {
            total -= size;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    struct TestDir(PathBuf);

    impl TestDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("okshell-{name}-{}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        /// Creates a file of 10 bytes that was last used `age` seconds ago.
        fn file(&self, name: &str, age: u64) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, [0; 10]).unwrap();
            let time = SystemTime::now() - Duration::from_secs(age);
            let file = File::options().append(true).open(&path).unwrap();
            file.set_modified(time).unwrap();
            path
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }

    #[test]
    fn deletes_the_least_recently_used_copies() {
        let dir = TestDir::new("prune");
        let keep = dir.file("keep", 400);
        let old = dir.file("old", 300);
        let newer = dir.file("newer", 200);
        let newest = dir.file("newest", 100);

        delete_least_recently_used(&dir.0, &keep, 40);
        assert!(old.exists());
        delete_least_recently_used(&dir.0, &keep, 25);
        assert!(!old.exists() && !newer.exists());
        assert!(keep.exists() && newest.exists());
    }

    #[test]
    fn each_video_and_filter_has_its_own_copy() {
        let dir = TestDir::new("key");
        let video = dir.file("video", 100);
        let path = |clut: &[u8], size| {
            let copy = FilteredCopy::new(&dir.0, &video, clut, size).unwrap();
            copy.path().to_path_buf()
        };
        let original = path(&[1], (10, 10));
        assert_eq!(path(&[1], (10, 10)), original);
        assert_ne!(path(&[2], (10, 10)), original);
        assert_ne!(path(&[1], (20, 10)), original);
        dir.file("video", 50);
        assert_ne!(path(&[1], (10, 10)), original);
        assert!(FilteredCopy::new(&dir.0, &dir.0.join("gone"), &[1], (1, 1)).is_err());
    }

    #[test]
    fn only_saved_copies_stay() {
        let dir = TestDir::new("partial");
        let video = dir.file("video", 100);
        let copy = FilteredCopy::new(&dir.0.join("copies"), &video, &[1], (1, 1)).unwrap();
        assert!(!copy.use_existing());
        drop(copy.create().unwrap());
        assert_eq!(fs::read_dir(dir.0.join("copies")).unwrap().count(), 0);
        copy.create().unwrap().save().unwrap();
        assert!(copy.use_existing());
        assert_eq!(fs::read_dir(dir.0.join("copies")).unwrap().count(), 1);
    }
}
