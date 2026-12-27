use std::hash::{Hash, Hasher};
use std::sync::Arc;

use time::OffsetDateTime;

/// Cheap to clone: the content and the image preview are shared, not copied.
#[derive(Clone, Debug)]
pub struct ClipboardEntry {
    pub id: u64,
    pub timestamp: OffsetDateTime,
    pub mime_type: String,
    pub data: Arc<[u8]>,
    pub preview: EntryPreview,
    pub content_hash: u64,
}

impl ClipboardEntry {
    pub fn content_hash(data: &[u8]) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        data.hash(&mut hasher);
        hasher.finish()
    }

    /// Bytes of memory the content and the preview take up.
    pub(crate) fn size(&self) -> usize {
        let preview = match &self.preview {
            EntryPreview::Text(text) => text.len(),
            EntryPreview::Image { rgba, .. } => rgba.len(),
            EntryPreview::Binary { .. } => 0,
        };
        self.data.len() + preview
    }
}

#[derive(Clone, Debug)]
pub enum EntryPreview {
    Text(String),
    Image {
        rgba: Arc<[u8]>,
        width: u32,
        height: u32,
    },
    Binary {
        mime_type: String,
        size: usize,
    },
}

impl EntryPreview {
    pub const TEXT_PREVIEW_LEN: usize = 200;
    pub const THUMBNAIL_SIZE: u32 = 512;
}
