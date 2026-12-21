use super::SensorUsage;
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};
use rustix::io::Errno;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;

/// Apps open every camera for a moment just to list them. Waiting this long
/// before looking keeps that from flashing the indicator.
const SETTLE: Duration = Duration::from_millis(300);

/// Watches the camera nodes in `dev`, normally `/dev`.
pub(super) async fn watch(dev: &Path, publish: impl Fn(SensorUsage)) -> io::Result<()> {
    let mut cameras = Cameras::new(dev)?;
    loop {
        let paths = cameras.paths();
        let users = tokio::task::spawn_blocking(move || users(&paths))
            .await
            .map_err(io::Error::other)?;
        publish(SensorUsage::new(
            !users.is_empty() || cameras.has_opens(),
            users,
        ));

        cameras.changed().await?;
    }
}

struct Cameras {
    dev: PathBuf,
    inotify: AsyncFd<OwnedFd>,
    /// By inotify watch descriptor.
    nodes: HashMap<i32, Node>,
}

struct Node {
    path: PathBuf,
    /// Opens minus closes seen so far. Some processes (sandboxed ones, other
    /// users') hide their open files, and this still notices them.
    opens: u32,
}

impl Cameras {
    fn new(dev: &Path) -> io::Result<Self> {
        let fd = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)?;
        // ATTRIB because udev grants access shortly after a node is created.
        inotify::add_watch(
            &fd,
            dev,
            WatchFlags::CREATE | WatchFlags::DELETE | WatchFlags::ATTRIB,
        )?;
        // SAFETY: an `OwnedFd` stays open and keeps the same descriptor until it
        // is dropped, and it is never replaced while the `AsyncFd` owns it.
        let inotify = unsafe { AsyncFd::register_with_interest(fd, Interest::READABLE) }?;
        let mut cameras = Self {
            dev: dev.to_path_buf(),
            inotify,
            nodes: HashMap::new(),
        };
        for entry in std::fs::read_dir(dev)?.flatten() {
            cameras.add(&entry.file_name());
        }
        Ok(cameras)
    }

    fn add(&mut self, name: &OsStr) {
        if !is_camera(name) || self.nodes.values().any(|n| n.path.ends_with(name)) {
            return;
        }
        let path = self.dev.join(name);
        // Fails without read access; retried when the permissions change.
        if let Ok(wd) = inotify::add_watch(
            self.inotify.get_ref(),
            &path,
            WatchFlags::OPEN | WatchFlags::CLOSE,
        ) {
            self.nodes.insert(wd, Node { path, opens: 0 });
        }
    }

    fn paths(&self) -> Vec<PathBuf> {
        self.nodes.values().map(|n| n.path.clone()).collect()
    }

    fn has_opens(&self) -> bool {
        self.nodes.values().any(|n| n.opens > 0)
    }

    /// Waits until a camera is opened, closed, plugged in or removed.
    async fn changed(&mut self) -> io::Result<()> {
        loop {
            self.inotify.readable().await?.clear_ready();
            if self.read_events()? {
                break;
            }
        }
        tokio::time::sleep(SETTLE).await;
        self.read_events()?;
        Ok(())
    }

    /// Handles all pending events. Returns whether any concerned a camera.
    fn read_events(&mut self) -> io::Result<bool> {
        let mut relevant = false;
        let mut created = Vec::new();
        let mut buf = [MaybeUninit::uninit(); 4096];
        let mut reader = inotify::Reader::new(self.inotify.get_ref(), &mut buf);
        loop {
            let event = match reader.next() {
                Ok(event) => event,
                Err(Errno::AGAIN) => break,
                Err(Errno::INTR) => continue,
                Err(err) => return Err(err.into()),
            };
            let flags = event.events();

            if flags.contains(ReadFlags::QUEUE_OVERFLOW) {
                // Events were lost, so the counts can't be trusted anymore.
                self.nodes.values_mut().for_each(|n| n.opens = 0);
                relevant = true;
            } else if flags.contains(ReadFlags::IGNORED) {
                relevant |= self.nodes.remove(&event.wd()).is_some();
            } else if let Some(node) = self.nodes.get_mut(&event.wd()) {
                if flags.contains(ReadFlags::OPEN) {
                    node.opens += 1;
                } else if flags.intersects(ReadFlags::CLOSE_WRITE | ReadFlags::CLOSE_NOWRITE) {
                    node.opens = node.opens.saturating_sub(1);
                }
                relevant = true;
            } else if let Some(name) = event.file_name() {
                let name = OsStr::new(name.to_str().unwrap_or_default());
                if !is_camera(name) {
                    continue;
                }
                if flags.contains(ReadFlags::DELETE) {
                    self.nodes.retain(|_, n| !n.path.ends_with(name));
                } else {
                    created.push(name.to_os_string());
                }
                relevant = true;
            }
        }
        for name in created {
            self.add(&name);
        }
        Ok(relevant)
    }
}

fn is_camera(name: &OsStr) -> bool {
    let Some(number) = name.to_str().and_then(|n| n.strip_prefix("video")) else {
        return false;
    };
    !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) && !is_virtual(name)
}

/// Loopback devices are held open by whatever feeds them (OBS, for example),
/// which isn't camera use.
fn is_virtual(name: &OsStr) -> bool {
    Path::new("/sys/class/video4linux")
        .join(name)
        .canonicalize()
        .is_ok_and(|path| path.starts_with("/sys/devices/virtual"))
}

/// Names of the processes that have any of `paths` open. Processes that can't
/// be inspected are skipped.
fn users(paths: &[PathBuf]) -> Vec<String> {
    if paths.is_empty() {
        return Vec::new();
    }
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    processes
        .flatten()
        .filter(|process| {
            process
                .file_name()
                .to_str()
                .is_some_and(|name| name.bytes().all(|b| b.is_ascii_digit()))
        })
        .filter(|process| {
            std::fs::read_dir(process.path().join("fd")).is_ok_and(|fds| {
                fds.flatten()
                    .filter_map(|fd| std::fs::read_link(fd.path()).ok())
                    .any(|target| paths.contains(&target))
            })
        })
        .filter_map(|process| std::fs::read_to_string(process.path().join("comm")).ok())
        .map(|name| name.trim().to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tokio::sync::mpsc;

    #[test]
    fn recognizes_camera_nodes() {
        assert!(is_camera(OsStr::new("video9001")));
        for name in ["video", "videodev", "null", "v4l"] {
            assert!(!is_camera(OsStr::new(name)), "{name}");
        }
    }

    /// Waits for the wanted state, since opens may be reported in steps.
    async fn expect(rx: &mut mpsc::UnboundedReceiver<SensorUsage>, active: bool) -> SensorUsage {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let usage = rx.recv().await.unwrap();
                if usage.active == active {
                    return usage;
                }
            }
        })
        .await
        .expect("no matching update")
    }

    #[tokio::test]
    async fn follows_opens_closes_and_hotplug() {
        let dir = std::env::temp_dir().join(format!("okshell-camera-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        File::create(dir.join("video9001")).unwrap();

        let (tx, mut rx) = mpsc::unbounded_channel();
        let watched = dir.clone();
        let task = tokio::spawn(async move {
            watch(&watched, |usage| {
                let _ = tx.send(usage);
            })
            .await
        });
        expect(&mut rx, false).await;

        let camera = File::open(dir.join("video9001")).unwrap();
        assert_eq!(expect(&mut rx, true).await.names.len(), 1);
        drop(camera);
        assert!(expect(&mut rx, false).await.names.is_empty());

        // Plugged in after the watcher started.
        File::create(dir.join("video9002")).unwrap();
        expect(&mut rx, false).await;
        let camera = File::open(dir.join("video9002")).unwrap();
        expect(&mut rx, true).await;
        drop(camera);
        expect(&mut rx, false).await;

        task.abort();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
