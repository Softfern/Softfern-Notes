//! Import notes from `.txt`, `.md` and `.json`. Imported notes always get new
//! identifiers so an import can never overwrite an existing note.

use std::path::Path;

use crate::config::is_hex_color;
use crate::models::Note;
use crate::services::export::ExportEnvelope;
use crate::{Result, SoftfernError};

const MAX_IMPORT_BYTES: u64 = 10 * 1024 * 1024;

/// Reads any supported file and returns brand-new notes.
pub fn import_file(path: &Path) -> Result<Vec<Note>> {
    if !path.is_file() {
        return Err(SoftfernError::Import("File does not exist".to_owned()));
    }
    let size = std::fs::metadata(path)?.len();
    if size > MAX_IMPORT_BYTES {
        return Err(SoftfernError::Import(
            "File is too large (10 MB limit)".to_owned(),
        ));
    }
    let contents = std::fs::read_to_string(path).map_err(|error| {
        SoftfernError::Import(format!("File must be valid UTF-8: {error}"))
    })?;
    if contents.trim().is_empty() {
        return Err(SoftfernError::Import("File is empty".to_owned()));
    }

    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "json" => import_json(&contents),
        "md" | "markdown" => Ok(vec![from_markdown(&contents)]),
        "txt" => Ok(vec![from_plain_text(&contents, path)]),
        other => Err(SoftfernError::Import(format!(
            "Unsupported file type: .{other}"
        ))),
    }
}

/// Parses both Softfern export envelopes and bare arrays of notes.
pub fn import_json(contents: &str) -> Result<Vec<Note>> {
    let value: serde_json::Value = serde_json::from_str(contents)?;
    let raw_notes: Vec<serde_json::Value> = if let Some(notes) = value.get("notes") {
        notes
            .as_array()
            .ok_or_else(|| SoftfernError::Import("'notes' must be an array".to_owned()))?
            .clone()
    } else if value.is_array() {
        value.as_array().unwrap().clone()
    } else {
        return Err(SoftfernError::Import(
            "Expected a notes array or Softfern export file".to_owned(),
        ));
    };
    if raw_notes.is_empty() {
        return Err(SoftfernError::Import("No notes found".to_owned()));
    }

    let mut result = Vec::with_capacity(raw_notes.len());
    for raw in raw_notes {
        result.push(parse_note_value(&raw)?);
    }
    Ok(result)
}

fn parse_note_value(raw: &serde_json::Value) -> Result<Note> {
    let title = raw
        .get("title")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("Imported note")
        .trim();
    let title = if title.is_empty() {
        "Imported note"
    } else {
        title
    };
    let content = raw
        .get("content")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let color = raw
        .get("color")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("#F1F5EC");
    let color = if is_hex_color(color) {
        color
    } else {
        "#F1F5EC"
    };
    let mut note = Note::new(title, content, color);
    if let Some(pinned) = raw.get("pinned").and_then(serde_json::Value::as_bool) {
        note.pinned = pinned;
    }
    note.folder_id = None;
    note.tags.clear();
    Ok(note)
}

pub fn from_plain_text(contents: &str, path: &Path) -> Note {
    let mut lines = contents.lines();
    let first = lines.next().unwrap_or("").trim();
    let (title, rest) =
        if first.chars().count() <= 80 && !first.is_empty() && !first.ends_with('.') {
            (first.to_owned(), lines.collect::<Vec<_>>().join("\n"))
        } else {
            (
                path.file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or("Imported note")
                    .to_owned(),
                contents.trim().to_owned(),
            )
        };
    let content = rest.trim().to_owned();
    let title = if title.is_empty() {
        "Imported note".to_owned()
    } else {
        title
    };
    Note::new(title, content, "#F1F5EC")
}

pub fn from_markdown(contents: &str) -> Note {
    let mut title = None;
    let mut body = Vec::new();
    for line in contents.lines() {
        if title.is_none()
            && let Some(heading) = line.strip_prefix("# ")
        {
            title = Some(heading.trim().to_owned());
            continue;
        }
        body.push(line);
    }
    Note::new(
        title
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "Imported note".to_owned()),
        body.join("\n").trim().to_owned(),
        "#F1F5EC",
    )
}

/// Helper used by the file dialog filters.
pub fn supported_extensions() -> &'static [&'static str] {
    &["txt", "md", "markdown", "json"]
}

/// Validates an export envelope before an import is accepted.
pub fn validate_envelope(envelope: &ExportEnvelope) -> Result<()> {
    if envelope.format != "softfern-notes" || envelope.version == 0 {
        return Err(SoftfernError::Import(
            "Unsupported export format".to_owned(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::export::{ExportFormat, export_notes};

    #[test]
    fn import_text_and_markdown() {
        let dir = tempfile::tempdir().unwrap();
        let txt = dir.path().join("hello.txt");
        std::fs::write(&txt, "My title\nLine one\nLine two").unwrap();
        let notes = import_file(&txt).unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title, "My title");
        assert_eq!(notes[0].content, "Line one\nLine two");

        let md = dir.path().join("hello.md");
        std::fs::write(&md, "# Heading\n\n**bold** text").unwrap();
        let notes = import_file(&md).unwrap();
        assert_eq!(notes[0].title, "Heading");
        assert!(notes[0].content.contains("bold"));
    }

    #[test]
    fn import_json_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let source = vec![Note::new("A", "alpha", "#ABCDEF")];
        let path = dir.path().join("notes.json");
        export_notes(&source, &path, ExportFormat::Json).unwrap();
        let imported = import_file(&path).unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].title, "A");
        assert_ne!(imported[0].id, source[0].id);
    }

    #[test]
    fn invalid_files_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.json");
        std::fs::write(&path, "{\"notes\": 42}").unwrap();
        assert!(import_file(&path).is_err());

        let empty = dir.path().join("empty.txt");
        std::fs::write(&empty, "   ").unwrap();
        assert!(import_file(&empty).is_err());

        let binary = dir.path().join("x.png");
        std::fs::write(&binary, "hi").unwrap();
        assert!(import_file(&binary).is_err());
    }
}
