use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::entry::ClipboardEntry;

#[derive(Clone)]
pub struct ClipboardHistory {
    inner: Arc<Mutex<HistoryInner>>,
}

struct HistoryInner {
    entries: VecDeque<ClipboardEntry>,
    max_entries: usize,
    max_bytes: usize,
    next_id: u64,
}

impl HistoryInner {
    /// Drop the oldest entries until the history is within its limits. The
    /// newest entry always stays.
    fn trim(&mut self) {
        let mut bytes: usize = self.entries.iter().map(ClipboardEntry::size).sum();
        while self.entries.len() > 1
            && (self.entries.len() > self.max_entries || bytes > self.max_bytes)
        {
            if let Some(oldest) = self.entries.pop_back() {
                bytes -= oldest.size();
            }
        }
    }
}

impl ClipboardHistory {
    /// Keeps at most `max_entries` entries that together take up at most
    /// `max_bytes`.
    pub fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            inner: Arc::new(Mutex::new(HistoryInner {
                entries: VecDeque::with_capacity(max_entries),
                max_entries,
                max_bytes,
                next_id: 1,
            })),
        }
    }

    /// Push a new entry, deduplicating against existing entries.
    ///
    /// If an entry with the same content hash already exists, it is moved
    /// to the front (most recent) and its timestamp is updated, rather than
    /// inserting a duplicate.
    ///
    /// Returns the id of the (new or promoted) entry.
    pub fn push(&self, mut entry: ClipboardEntry) -> u64 {
        let mut inner = self.inner.lock().unwrap();

        // Deduplicate: if the same content exists, remove it so we can
        // re-insert at the front with an updated timestamp.
        if let Some(pos) = inner
            .entries
            .iter()
            .position(|e| e.content_hash == entry.content_hash)
        {
            let existing = inner.entries.remove(pos).unwrap();
            // Reuse the existing id so any external references stay valid.
            entry.id = existing.id;
            // Widgets may still hold the existing entry, so share its content
            // instead of keeping a second copy.
            entry.data = existing.data;
            if entry.mime_type == existing.mime_type {
                entry.preview = existing.preview;
            }
        } else {
            entry.id = inner.next_id;
            inner.next_id += 1;
        }

        let id = entry.id;
        inner.entries.push_front(entry);
        inner.trim();
        id
    }

    pub fn entries(&self) -> Vec<ClipboardEntry> {
        let inner = self.inner.lock().unwrap();
        inner.entries.iter().cloned().collect()
    }

    pub fn get(&self, id: u64) -> Option<ClipboardEntry> {
        let inner = self.inner.lock().unwrap();
        inner.entries.iter().find(|e| e.id == id).cloned()
    }

    pub fn remove(&self, id: u64) -> bool {
        let mut inner = self.inner.lock().unwrap();
        if let Some(pos) = inner.entries.iter().position(|e| e.id == id) {
            inner.entries.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn clear(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.entries.clear();
    }

    /// Move an entry to the front of the history without changing its id.
    pub fn promote(&self, id: u64) {
        let mut inner = self.inner.lock().unwrap();
        if let Some(pos) = inner.entries.iter().position(|e| e.id == id) {
            let mut entry = inner.entries.remove(pos).unwrap();
            entry.timestamp = time::OffsetDateTime::now_utc();
            inner.entries.push_front(entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::EntryPreview;
    use std::sync::Arc;

    fn entry(fill: u8, len: usize) -> ClipboardEntry {
        let data = vec![fill; len];
        ClipboardEntry {
            id: 0,
            timestamp: time::OffsetDateTime::now_utc(),
            mime_type: "image/png".to_string(),
            content_hash: ClipboardEntry::content_hash(&data),
            preview: EntryPreview::Image {
                rgba: vec![fill; 4].into(),
                width: 1,
                height: 1,
            },
            data: data.into(),
        }
    }

    fn ids(history: &ClipboardHistory) -> Vec<u64> {
        history.entries().iter().map(|e| e.id).collect()
    }

    #[test]
    fn oldest_entries_go_when_there_are_too_many() {
        let history = ClipboardHistory::new(2, 1000);
        for fill in 0..3 {
            history.push(entry(fill, 10));
        }
        assert_eq!(ids(&history), [3, 2]);
    }

    #[test]
    fn oldest_entries_go_when_they_take_up_too_much() {
        // Each takes 14 bytes with its preview, so two fit but three don't.
        let history = ClipboardHistory::new(100, 41);
        for fill in 0..3 {
            history.push(entry(fill, 10));
        }
        assert_eq!(ids(&history), [3, 2]);

        // One big entry can push out several small ones.
        history.push(entry(3, 30));
        assert_eq!(ids(&history), [4]);
    }

    #[test]
    fn newest_entry_stays_even_if_too_big() {
        let history = ClipboardHistory::new(100, 5);
        history.push(entry(0, 10));
        assert_eq!(ids(&history), [1]);
    }

    #[test]
    fn copies_share_their_content() {
        let history = ClipboardHistory::new(100, 1000);
        history.push(entry(0, 10));
        let shown = history.entries().remove(0);

        // Copying the same thing again keeps the content already in memory.
        history.push(entry(1, 10));
        assert_eq!(history.push(entry(0, 10)), shown.id);
        assert_eq!(ids(&history), [1, 2]);
        assert!(Arc::ptr_eq(&shown.data, &history.entries()[0].data));
    }
}
