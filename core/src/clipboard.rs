//! Local in-memory clipboard history (retained from PixelBoard's non-AI feature set).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipItem {
    pub id: u64,
    pub text: String,
    pub pinned: bool,
}

#[derive(Debug, Clone)]
pub struct ClipboardHistory {
    next_id: u64,
    max_unpinned: usize,
    items: Vec<ClipItem>,
}

impl Default for ClipboardHistory {
    fn default() -> Self {
        Self::new(100)
    }
}

impl ClipboardHistory {
    pub fn new(max_unpinned: usize) -> Self {
        Self {
            next_id: 1,
            max_unpinned,
            items: Vec::new(),
        }
    }

    pub fn push(&mut self, text: impl Into<String>) -> u64 {
        let text = text.into();
        if let Some(existing) = self.items.iter().position(|c| c.text == text) {
            let item = self.items.remove(existing);
            let id = item.id;
            self.items.insert(0, item);
            return id;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.items.insert(
            0,
            ClipItem {
                id,
                text,
                pinned: false,
            },
        );
        self.trim_unpinned();
        id
    }

    pub fn toggle_pin(&mut self, id: u64) -> bool {
        if let Some(item) = self.items.iter_mut().find(|c| c.id == id) {
            item.pinned = !item.pinned;
            return true;
        }
        false
    }

    pub fn clear_unpinned(&mut self) {
        self.items.retain(|c| c.pinned);
    }

    pub fn clear_all(&mut self) {
        self.items.clear();
    }

    pub fn items(&self) -> &[ClipItem] {
        &self.items
    }

    fn trim_unpinned(&mut self) {
        let mut unpinned_seen = 0usize;
        let max_unpinned = self.max_unpinned;
        self.items.retain(|item| {
            if item.pinned {
                return true;
            }
            unpinned_seen += 1;
            unpinned_seen <= max_unpinned
        });
    }
}
