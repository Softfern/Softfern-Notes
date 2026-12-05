//! Export notes to plain text, Markdown or JSON. Export is entirely local.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::models::Note;
use crate::{Result, SoftfernError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Txt,
    Markdown,
    Json,
}

impl ExportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Txt => "txt",
            Self::Markdown => "md",
            Self::Json => "json",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Txt => "Plain text (.txt)",
            Self::Markdown => "Markdown (.md)",
            Self::Json => "Softfern JSON (.json)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportEnvelope {
    pub format: String,
    pub version: u32,
    pub exported_at: i64,
    pub notes: Vec<Note>,
}

pub fn note_as_text(note: &Note, format: ExportFormat) -> String {
    match format {
        ExportFormat::Txt => format!("{}\n\n{}", note.title, note.content),
        ExportFormat::Markdown => {
            let tags = if note.tags.is_empty() {
                String::new()
            } else {
                format!("\n\nTags: {}", note.tags.join(", "))
            };
            format!("# {}\n\n{}{}", note.title, note.content, tags)
        }
        ExportFormat::Json => serde_json::to_string_pretty(note).unwrap_or_default(),
    }
}

pub fn export_notes(notes: &[Note], path: &Path, format: ExportFormat) -> Result<()> {
    if notes.is_empty() {
        return Err(SoftfernError::Export("No notes selected".to_owned()));
    }
    let contents = match format {
        ExportFormat::Json => serde_json::to_string_pretty(&ExportEnvelope {
            format: "softfern-notes".to_owned(),
            version: 1,
            exported_at: chrono::Utc::now().timestamp_millis(),
            notes: notes.to_vec(),
        })?,
        _ => notes
            .iter()
            .map(|note| note_as_text(note, format))
            .collect::<Vec<_>>()
            .join("\n\n---\n\n"),
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, contents)?;
    Ok(())
}

/// Exports each note as its own file inside a directory.
pub fn export_separate(notes: &[Note], dir: &Path, format: ExportFormat) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    for note in notes {
        let name = format!(
            "{}.{}",
            crate::utils::safe_filename(&note.title),
            format.extension()
        );
        std::fs::write(dir.join(name), note_as_text(note, format))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_formats() {
        let note = Note::new("Title", "Body text", "#F1F5EC");
        assert!(note_as_text(&note, ExportFormat::Txt).contains("Body text"));
        assert!(note_as_text(&note, ExportFormat::Markdown).starts_with("# Title"));
        let json = note_as_text(&note, ExportFormat::Json);
        assert!(json.contains("\"id\""));
    }

    #[test]
    fn export_files_and_envelope() {
        let dir = tempfile::tempdir().unwrap();
        let notes = vec![
            Note::new("A", "one", "#F1F5EC"),
            Note::new("B", "two", "#F1F5EC"),
        ];
        let json_path = dir.path().join("notes.json");
        export_notes(&notes, &json_path, ExportFormat::Json).unwrap();
        let envelope: ExportEnvelope =
            serde_json::from_str(&std::fs::read_to_string(&json_path).unwrap()).unwrap();
        assert_eq!(envelope.notes.len(), 2);

        let text_path = dir.path().join("notes.txt");
        export_notes(&notes, &text_path, ExportFormat::Txt).unwrap();
        assert!(std::fs::read_to_string(text_path).unwrap().contains("---"));

        let separate = dir.path().join("separate");
        export_separate(&notes, &separate, ExportFormat::Markdown).unwrap();
        assert_eq!(std::fs::read_dir(separate).unwrap().count(), 2);
    }
}
