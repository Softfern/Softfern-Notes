//! SQL queries. Every function here receives a `Connection` and returns
//! domain models; no UI types are used.

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tracing::warn;

use crate::models::{Folder, Note, Tag};
use crate::{Result, SoftfernError};

fn bool_from_int(value: i64) -> bool {
    value != 0
}

fn note_from_row(row: &Row<'_>, connection: &Connection) -> rusqlite::Result<Note> {
    let id: String = row.get("id")?;
    Ok(Note {
        id: id.clone(),
        title: row.get("title")?,
        content: row.get("content")?,
        color: row.get("color")?,
        folder_id: row.get("folder_id")?,
        tags: tags_for_note(connection, &id).unwrap_or_default(),
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        pinned: bool_from_int(row.get("pinned")?),
        archived: bool_from_int(row.get("archived")?),
        deleted: bool_from_int(row.get("deleted")?),
        x: row.get("x")?,
        y: row.get("y")?,
        width: row.get("width")?,
        height: row.get("height")?,
        always_on_top: bool_from_int(row.get("always_on_top")?),
        opacity: row.get::<_, f64>("opacity").unwrap_or(1.0) as f32,
    })
}

const NOTE_COLUMNS: &str = "id, title, content, color, folder_id, created_at, updated_at, \
                            pinned, archived, deleted, x, y, width, height, always_on_top, opacity";

/// Returns all non-deleted notes. Pass `include_deleted` for the trash view.
pub fn list_notes(connection: &Connection, include_deleted: bool) -> Result<Vec<Note>> {
    let sql = if include_deleted {
        format!("SELECT {NOTE_COLUMNS} FROM notes")
    } else {
        format!("SELECT {NOTE_COLUMNS} FROM notes WHERE deleted = 0")
    };
    let mut statement = connection.prepare_cached(&sql)?;
    let rows = statement.query_map([], |row| note_from_row(row, connection))?;
    let mut notes = Vec::new();
    for note in rows {
        notes.push(note?);
    }
    Ok(notes)
}

pub fn get_note(connection: &Connection, id: &str) -> Result<Option<Note>> {
    let sql = format!("SELECT {NOTE_COLUMNS} FROM notes WHERE id = ?1");
    connection
        .query_row(&sql, [id], |row| note_from_row(row, connection))
        .optional()
        .map_err(Into::into)
}

/// Inserts or updates a note and its tag relations atomically.
pub fn save_note(connection: &Connection, note: &Note) -> Result<()> {
    let tx = connection.unchecked_transaction()?;
    {
        tx.execute(
            r#"
            INSERT INTO notes (
                id, title, content, color, folder_id, created_at, updated_at,
                pinned, archived, deleted, x, y, width, height, always_on_top, opacity
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
            ON CONFLICT(id) DO UPDATE SET
                title=excluded.title, content=excluded.content, color=excluded.color,
                folder_id=excluded.folder_id, updated_at=excluded.updated_at,
                pinned=excluded.pinned, archived=excluded.archived, deleted=excluded.deleted,
                x=excluded.x, y=excluded.y, width=excluded.width, height=excluded.height,
                always_on_top=excluded.always_on_top, opacity=excluded.opacity
            "#,
            params![
                note.id,
                note.title,
                note.content,
                note.color,
                note.folder_id,
                note.created_at,
                note.updated_at,
                note.pinned,
                note.archived,
                note.deleted,
                note.x,
                note.y,
                note.width,
                note.height,
                note.always_on_top,
                note.opacity as f64,
            ],
        )?;
        tx.execute("DELETE FROM note_tags WHERE note_id = ?1", [&note.id])?;
        let mut insert_tag = tx.prepare_cached(
            "INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)",
        )?;
        for tag_id in &note.tags {
            insert_tag.execute(params![note.id, tag_id])?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn duplicate_note(connection: &Connection, id: &str) -> Result<Option<Note>> {
    let mut source = match get_note(connection, id)? {
        Some(note) => note,
        None => return Ok(None),
    };
    source.id = uuid::Uuid::new_v4().to_string();
    source.title = format!("{} (copy)", source.title);
    source.touch();
    source.x = None;
    source.y = None;
    save_note(connection, &source)?;
    Ok(Some(source))
}

/// Moves a note to trash. Nothing is permanently removed.
pub fn trash_note(connection: &Connection, id: &str) -> Result<()> {
    let mut note = get_note(connection, id)?
        .ok_or_else(|| SoftfernError::Database("Note no longer exists".to_owned()))?;
    note.deleted = true;
    note.touch();
    save_note(connection, &note)
}

pub fn restore_note(connection: &Connection, id: &str) -> Result<()> {
    let mut note = get_note(connection, id)?
        .ok_or_else(|| SoftfernError::Database("Note no longer exists".to_owned()))?;
    note.deleted = false;
    note.archived = false;
    note.touch();
    save_note(connection, &note)
}

pub fn permanently_delete_note(connection: &Connection, id: &str) -> Result<()> {
    let tx = connection.unchecked_transaction()?;
    tx.execute("DELETE FROM note_tags WHERE note_id = ?1", [id])?;
    tx.execute("DELETE FROM window_states WHERE note_id = ?1", [id])?;
    tx.execute("DELETE FROM notes WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(())
}

pub fn empty_trash(connection: &Connection) -> Result<usize> {
    let ids: Vec<String> = {
        let mut statement =
            connection.prepare_cached("SELECT id FROM notes WHERE deleted = 1")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    for id in &ids {
        permanently_delete_note(connection, id)?;
    }
    Ok(ids.len())
}

/// Case-insensitive search over title and content of active notes.
pub fn search_notes(connection: &Connection, query: &str) -> Result<Vec<Note>> {
    let escaped = query
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let pattern = format!("%{escaped}%");
    let mut statement = connection.prepare_cached(
        &format!(
            "SELECT {NOTE_COLUMNS} FROM notes WHERE deleted = 0 AND \
             (title LIKE ?1 ESCAPE '\\' COLLATE NOCASE OR content LIKE ?1 ESCAPE '\\' COLLATE NOCASE)"
        ),
    )?;
    let rows = statement.query_map([pattern], |row| note_from_row(row, connection))?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

pub fn notes_in_folder(connection: &Connection, folder_id: &str) -> Result<Vec<Note>> {
    let sql =
        format!("SELECT {NOTE_COLUMNS} FROM notes WHERE folder_id = ?1 AND deleted = 0");
    let mut statement = connection.prepare_cached(&sql)?;
    let rows = statement.query_map([folder_id], |row| note_from_row(row, connection))?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

pub fn notes_with_tag(connection: &Connection, tag_id: &str) -> Result<Vec<Note>> {
    let sql = format!(
        "SELECT {NOTE_COLUMNS} FROM notes n \
         JOIN note_tags nt ON nt.note_id = n.id \
         WHERE nt.tag_id = ?1 AND n.deleted = 0"
    );
    let mut statement = connection.prepare_cached(&sql)?;
    let rows = statement.query_map([tag_id], |row| note_from_row(row, connection))?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

// ---------------------------------------------------------------------------
// Folders
// ---------------------------------------------------------------------------

fn folder_from_row(row: &Row<'_>) -> rusqlite::Result<Folder> {
    Ok(Folder {
        id: row.get("id")?,
        name: row.get("name")?,
        color: row.get("color")?,
        created_at: row.get("created_at")?,
    })
}

pub fn list_folders(connection: &Connection) -> Result<Vec<Folder>> {
    let mut statement = connection.prepare_cached(
        "SELECT id, name, color, created_at FROM folders ORDER BY name",
    )?;
    let rows = statement.query_map([], folder_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

pub fn save_folder(connection: &Connection, folder: &Folder) -> Result<()> {
    connection.execute(
        "INSERT INTO folders (id, name, color, created_at) VALUES (?1, ?2, ?3, ?4) \
         ON CONFLICT(id) DO UPDATE SET name=excluded.name, color=excluded.color",
        params![folder.id, folder.name, folder.color, folder.created_at],
    )?;
    Ok(())
}

/// Deletes a folder without deleting the notes it contained.
pub fn delete_folder(connection: &Connection, id: &str) -> Result<()> {
    connection.execute("DELETE FROM folders WHERE id = ?1", [id])?;
    Ok(())
}

pub fn folder_note_count(connection: &Connection, folder_id: &str) -> Result<usize> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM notes WHERE folder_id = ?1 AND deleted = 0",
        [folder_id],
        |row| row.get(0),
    )?;
    Ok(count as usize)
}

// ---------------------------------------------------------------------------
// Tags
// ---------------------------------------------------------------------------

fn tag_from_row(row: &Row<'_>) -> rusqlite::Result<Tag> {
    Ok(Tag {
        id: row.get("id")?,
        name: row.get("name")?,
        color: row.get("color")?,
    })
}

pub fn list_tags(connection: &Connection) -> Result<Vec<Tag>> {
    let mut statement =
        connection.prepare_cached("SELECT id, name, color FROM tags ORDER BY name")?;
    let rows = statement.query_map([], tag_from_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

pub fn save_tag(connection: &Connection, tag: &Tag) -> Result<()> {
    connection.execute(
        "INSERT INTO tags (id, name, color) VALUES (?1, ?2, ?3) \
         ON CONFLICT(id) DO UPDATE SET name=excluded.name, color=excluded.color",
        params![tag.id, tag.name, tag.color],
    )?;
    Ok(())
}

/// Renames a tag everywhere. Conflicting renames are reported to the caller.
pub fn rename_tag(connection: &Connection, id: &str, new_name: &str) -> Result<()> {
    let exists: Option<String> = connection
        .query_row("SELECT id FROM tags WHERE name = ?1", [new_name], |row| {
            row.get(0)
        })
        .optional()?;
    if exists.as_deref().is_some_and(|other| other != id) {
        return Err(SoftfernError::InvalidInput(
            "A tag with that name exists".to_owned(),
        ));
    }
    connection.execute(
        "UPDATE tags SET name = ?1 WHERE id = ?2",
        params![new_name, id],
    )?;
    Ok(())
}

/// Deletes a tag and its relations; notes themselves are never deleted.
pub fn delete_tag(connection: &Connection, id: &str) -> Result<()> {
    let tx = connection.unchecked_transaction()?;
    tx.execute("DELETE FROM note_tags WHERE tag_id = ?1", [id])?;
    tx.execute("DELETE FROM tags WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(())
}

fn tags_for_note(connection: &Connection, note_id: &str) -> Result<Vec<String>> {
    let mut statement = connection.prepare_cached(
        "SELECT t.id FROM tags t JOIN note_tags nt ON nt.tag_id = t.id \
         WHERE nt.note_id = ?1 ORDER BY t.name",
    )?;
    let rows = statement.query_map([note_id], |row| row.get::<_, String>(0))?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

// ---------------------------------------------------------------------------
// Settings and window state
// ---------------------------------------------------------------------------

pub fn get_setting<T: DeserializeOwned>(
    connection: &Connection,
    key: &str,
) -> Result<Option<T>> {
    let value: Option<String> = connection
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .optional()?;
    match value {
        Some(json) => serde_json::from_str(&json).map(Some).map_err(|error| {
            warn!("Invalid stored setting {key}: {error}");
            SoftfernError::Config(format!("Setting '{key}' is invalid: {error}"))
        }),
        None => Ok(None),
    }
}

pub fn set_setting<T: Serialize>(
    connection: &Connection,
    key: &str,
    value: &T,
) -> Result<()> {
    let json = serde_json::to_string(value)?;
    connection.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) \
         ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![key, json],
    )?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowState {
    pub open: bool,
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub always_on_top: bool,
    pub opacity: f32,
}

pub fn save_window_state(
    connection: &Connection,
    note_id: &str,
    state: &WindowState,
) -> Result<()> {
    connection.execute(
        "INSERT INTO window_states (note_id, open, x, y, width, height, always_on_top, opacity) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) \
         ON CONFLICT(note_id) DO UPDATE SET open=excluded.open, x=excluded.x, y=excluded.y, \
         width=excluded.width, height=excluded.height, always_on_top=excluded.always_on_top, \
         opacity=excluded.opacity",
        params![
            note_id,
            state.open,
            state.x,
            state.y,
            state.width,
            state.height,
            state.always_on_top,
            state.opacity as f64,
        ],
    )?;
    Ok(())
}

pub fn get_window_state(
    connection: &Connection,
    note_id: &str,
) -> Result<Option<WindowState>> {
    connection
        .query_row(
            "SELECT open, x, y, width, height, always_on_top, opacity \
             FROM window_states WHERE note_id = ?1",
            [note_id],
            |row| {
                Ok(WindowState {
                    open: bool_from_int(row.get("open")?),
                    x: row.get("x")?,
                    y: row.get("y")?,
                    width: row.get("width")?,
                    height: row.get("height")?,
                    always_on_top: bool_from_int(row.get("always_on_top")?),
                    opacity: row.get::<_, f64>("opacity").unwrap_or(1.0) as f32,
                })
            },
        )
        .optional()
        .map_err(Into::into)
}

pub fn open_window_ids(connection: &Connection) -> Result<Vec<String>> {
    let mut statement = connection.prepare_cached(
        "SELECT note_id FROM window_states WHERE open = 1 AND \
         note_id IN (SELECT id FROM notes WHERE deleted = 0)",
    )?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    fn db() -> Database {
        Database::in_memory().unwrap()
    }

    #[test]
    fn note_crud_and_search() {
        let db = db();
        db.with(|conn| {
            let note = Note::new("Shopping", "Buy oat milk", "#F1F5EC");
            save_note(conn, &note)?;
            assert!(get_note(conn, &note.id)?.is_some());
            assert_eq!(search_notes(conn, "OAT")?.len(), 1);
            assert!(search_notes(conn, "piano")?.is_empty());

            let mut edited = note.clone();
            edited.content = "Buy coffee".to_owned();
            save_note(conn, &edited)?;
            assert_eq!(get_note(conn, &note.id)?.unwrap().content, "Buy coffee");

            trash_note(conn, &note.id)?;
            assert!(list_notes(conn, false)?.iter().all(|n| n.id != note.id));
            restore_note(conn, &note.id)?;
            assert_eq!(list_notes(conn, false)?.len(), 1);
            permanently_delete_note(conn, &note.id)?;
            assert!(list_notes(conn, true)?.is_empty());
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn duplicate_keeps_original() {
        let db = db();
        db.with(|conn| {
            let note = Note::new("Ideas", "content", "#F1F5EC");
            save_note(conn, &note)?;
            let copy = duplicate_note(conn, &note.id)?.unwrap();
            assert_ne!(copy.id, note.id);
            assert_eq!(list_notes(conn, false)?.len(), 2);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn folders_and_tags_do_not_delete_notes() {
        let db = db();
        db.with(|conn| {
            let folder = Folder::new("Work", "#E7EFE2");
            let tag = Tag::new("urgent", "#DCEBD9");
            save_folder(conn, &folder)?;
            save_tag(conn, &tag)?;
            let mut note = Note::new("Task", "Do it", "#F1F5EC");
            note.folder_id = Some(folder.id.clone());
            note.tags = vec![tag.id.clone()];
            save_note(conn, &note)?;

            assert_eq!(folder_note_count(conn, &folder.id)?, 1);
            assert_eq!(notes_with_tag(conn, &tag.id)?.len(), 1);

            delete_folder(conn, &folder.id)?;
            delete_tag(conn, &tag.id)?;
            let stored = get_note(conn, &note.id)?.unwrap();
            assert!(stored.folder_id.is_none());
            assert!(stored.tags.is_empty());
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn settings_and_window_state_roundtrip() {
        let db = db();
        db.with(|conn| {
            set_setting(conn, "theme", &"dark")?;
            let value: Option<String> = get_setting(conn, "theme")?;
            assert_eq!(value.as_deref(), Some("dark"));

            let note = Note::new("Sticky", "body", "#F1F5EC");
            save_note(conn, &note)?;
            save_window_state(
                conn,
                &note.id,
                &WindowState {
                    open: true,
                    x: Some(10.0),
                    y: Some(20.0),
                    width: Some(300.0),
                    height: Some(250.0),
                    always_on_top: true,
                    opacity: 0.9,
                },
            )?;
            let state = get_window_state(conn, &note.id)?.unwrap();
            assert!(state.open && state.always_on_top);
            assert_eq!(state.x, Some(10.0));
            assert_eq!(open_window_ids(conn)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}
