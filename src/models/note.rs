use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A single note. All data is stored locally in SQLite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    /// Hex colour, e.g. `#F4EFC7`.
    pub color: String,
    pub folder_id: Option<String>,
    /// Tag identifiers.
    pub tags: Vec<String>,
    /// Unix timestamp in milliseconds.
    pub created_at: i64,
    /// Unix timestamp in milliseconds.
    pub updated_at: i64,
    pub pinned: bool,
    pub archived: bool,
    pub deleted: bool,
    /// Sticky window geometry. `None` means "not set yet".
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub always_on_top: bool,
    pub opacity: f32,
}

impl Note {
    /// Creates a new note with a unique identifier and sane defaults.
    pub fn new(
        title: impl Into<String>,
        content: impl Into<String>,
        color: impl Into<String>,
    ) -> Self {
        let now = Utc::now().timestamp_millis();
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.into(),
            content: content.into(),
            color: color.into(),
            folder_id: None,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
            pinned: false,
            archived: false,
            deleted: false,
            x: None,
            y: None,
            width: None,
            height: None,
            always_on_top: false,
            opacity: 1.0,
        }
    }

    /// Marks the note as modified.
    pub fn touch(&mut self) {
        self.updated_at = Utc::now().timestamp_millis();
    }

    /// A short, single-line preview for the notes list.
    pub fn preview(&self) -> String {
        let flat = self
            .content
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .trim_start_matches(['#', '*', '-', '>', '`'])
            .trim()
            .to_owned();

        let mut preview: String = flat.chars().take(120).collect();
        if flat.chars().count() > 120 {
            preview.push('…');
        }
        if preview.is_empty() {
            "Empty note".to_owned()
        } else {
            preview
        }
    }

    /// Case-insensitive search across title and content.
    pub fn matches(&self, query: &str) -> bool {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return true;
        }
        self.title.to_lowercase().contains(&needle)
            || self.content.to_lowercase().contains(&needle)
    }

    /// Word count using Unicode whitespace boundaries.
    pub fn word_count(&self) -> usize {
        self.content.split_whitespace().count()
    }

    /// Character count (Unicode scalar values).
    pub fn char_count(&self) -> usize {
        self.content.chars().count()
    }
}

#[cfg(test)]
mod tests {
    use super::Note;

    #[test]
    fn new_note_has_unique_id() {
        let a = Note::new("A", "", "#E8F0E4");
        let b = Note::new("B", "", "#E8F0E4");
        assert_ne!(a.id, b.id);
        assert!(!a.pinned);
        assert!(!a.deleted);
    }

    #[test]
    fn search_matches_title_and_body() {
        let note = Note::new("Shopping", "Buy oat milk and coffee", "#E8F0E4");
        assert!(note.matches("shop"));
        assert!(note.matches("OAT"));
        assert!(!note.matches("piano"));
    }

    #[test]
    fn counts_and_preview() {
        let mut note = Note::new("Title", "# Heading\nHello world", "#E8F0E4");
        assert_eq!(note.word_count(), 4);
        assert_eq!(note.char_count(), 21);
        assert!(note.preview().starts_with("Heading"));
        let before = note.updated_at;
        note.touch();
        assert!(note.updated_at >= before);
    }
}
