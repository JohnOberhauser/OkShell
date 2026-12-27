mod entry;
mod history;
mod thumbnail;
mod watcher;

pub use entry::{ClipboardEntry, EntryPreview};
pub use history::ClipboardHistory;
pub use watcher::{ClipboardEvent, ClipboardWatcher};

use std::sync::OnceLock;

const MAX_ENTRIES: usize = 100;

/// Total for all entries, including image previews.
const MAX_HISTORY_BYTES: usize = 64 * 1024 * 1024;

static CLIPBOARD: OnceLock<ClipboardWatcher> = OnceLock::new();

pub fn clipboard_service() -> &'static ClipboardWatcher {
    CLIPBOARD.get_or_init(|| {
        ClipboardWatcher::start(MAX_ENTRIES, MAX_HISTORY_BYTES)
            .expect("Failed to start clipboard watcher")
    })
}
