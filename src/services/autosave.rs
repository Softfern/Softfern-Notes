//! Debounced saving state. The GUI only asks "is it time to save?"; all
//! blocking I/O happens in iced tasks, never inside `view`.

use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveStatus {
    Saved,
    Dirty,
    Saving,
    Error(String),
}

impl SaveStatus {
    pub fn label(&self) -> String {
        match self {
            Self::Saved => "All changes saved".to_owned(),
            Self::Dirty => "Unsaved changes".to_owned(),
            Self::Saving => "Saving…".to_owned(),
            Self::Error(message) => format!("Save failed: {message}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Autosave {
    interval: Duration,
    last_edit: Option<Instant>,
    last_save: Option<Instant>,
    pub status: SaveStatus,
}

impl Autosave {
    pub fn new(interval_ms: u64) -> Self {
        Self {
            interval: Duration::from_millis(interval_ms),
            last_edit: None,
            last_save: None,
            status: SaveStatus::Saved,
        }
    }

    pub fn set_interval(&mut self, interval_ms: u64) {
        self.interval = Duration::from_millis(interval_ms);
    }

    pub fn mark_edited(&mut self) {
        self.last_edit = Some(Instant::now());
        self.status = SaveStatus::Dirty;
    }

    pub fn mark_saving(&mut self) {
        self.status = SaveStatus::Saving;
    }

    pub fn mark_saved(&mut self) {
        self.last_edit = None;
        self.last_save = Some(Instant::now());
        self.status = SaveStatus::Saved;
    }

    pub fn mark_error(&mut self, message: impl Into<String>) {
        self.status = SaveStatus::Error(message.into());
    }

    pub fn is_dirty(&self) -> bool {
        self.last_edit.is_some() || matches!(self.status, SaveStatus::Error(_))
    }

    /// Returns true when enough quiet time has elapsed since the last edit.
    pub fn should_save(&self, now: Instant) -> bool {
        match self.last_edit {
            Some(edit) => now.duration_since(edit) >= self.interval,
            None => false,
        }
    }
}

/// Pure helper used by the tests and by `Autosave::should_save`.
pub fn is_due(last_edit_ms: Option<u128>, now_ms: u128, interval_ms: u128) -> bool {
    match last_edit_ms {
        Some(edit) => now_ms.saturating_sub(edit) >= interval_ms,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debounce_waits_for_quiet_period() {
        assert!(!is_due(Some(1000), 1200, 800));
        assert!(is_due(Some(1000), 1800, 800));
        assert!(!is_due(None, 10_000, 800));
    }

    #[test]
    fn status_lifecycle() {
        let mut autosave = Autosave::new(200);
        assert_eq!(autosave.status, SaveStatus::Saved);
        autosave.mark_edited();
        assert!(autosave.is_dirty());
        autosave.mark_saving();
        assert_eq!(autosave.status, SaveStatus::Saving);
        autosave.mark_saved();
        assert!(!autosave.is_dirty());
        autosave.mark_error("disk full");
        assert!(autosave.is_dirty());
        assert!(autosave.status.label().contains("disk full"));
    }
}
