//! Tiny, append-only migration system.
//!
//! Each entry in `MIGRATIONS` is applied once. `PRAGMA user_version` records
//! the current schema version. Migrations always run inside a transaction, so
//! an interrupted upgrade leaves the database untouched.

use rusqlite::Connection;
use tracing::info;

use crate::Result;

const MIGRATIONS: &[&str] = &[
    // v1: initial schema
    r#"
    CREATE TABLE folders (
        id         TEXT PRIMARY KEY NOT NULL,
        name       TEXT NOT NULL,
        color      TEXT NOT NULL DEFAULT '#E7EFE2',
        created_at INTEGER NOT NULL
    );

    CREATE TABLE tags (
        id    TEXT PRIMARY KEY NOT NULL,
        name  TEXT NOT NULL UNIQUE,
        color TEXT NOT NULL DEFAULT '#DCEBD9'
    );

    CREATE TABLE notes (
        id            TEXT PRIMARY KEY NOT NULL,
        title         TEXT NOT NULL DEFAULT '',
        content       TEXT NOT NULL DEFAULT '',
        color         TEXT NOT NULL DEFAULT '#F1F5EC',
        folder_id     TEXT REFERENCES folders(id) ON DELETE SET NULL,
        created_at    INTEGER NOT NULL,
        updated_at    INTEGER NOT NULL,
        pinned        INTEGER NOT NULL DEFAULT 0,
        archived      INTEGER NOT NULL DEFAULT 0,
        deleted       INTEGER NOT NULL DEFAULT 0,
        x             REAL,
        y             REAL,
        width         REAL,
        height        REAL,
        always_on_top INTEGER NOT NULL DEFAULT 0,
        opacity       REAL NOT NULL DEFAULT 1.0
    );

    CREATE TABLE note_tags (
        note_id TEXT NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
        tag_id  TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
        PRIMARY KEY (note_id, tag_id)
    );

    CREATE TABLE settings (
        key   TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL
    );

    CREATE TABLE window_states (
        note_id       TEXT PRIMARY KEY NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
        open          INTEGER NOT NULL DEFAULT 0,
        x             REAL,
        y             REAL,
        width         REAL,
        height        REAL,
        always_on_top INTEGER NOT NULL DEFAULT 0,
        opacity       REAL NOT NULL DEFAULT 1.0
    );

    CREATE TABLE meta (
        key   TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL
    );

    CREATE INDEX idx_notes_updated  ON notes(updated_at DESC);
    CREATE INDEX idx_notes_created  ON notes(created_at DESC);
    CREATE INDEX idx_notes_pinned   ON notes(pinned DESC, updated_at DESC);
    CREATE INDEX idx_notes_folder   ON notes(folder_id);
    CREATE INDEX idx_notes_state    ON notes(deleted, archived);
    CREATE INDEX idx_note_tags_tag  ON note_tags(tag_id);
    "#,
];

/// Applies every migration newer than the database's `user_version`.
pub fn apply(connection: &Connection) -> Result<()> {
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;

    let mut version: usize =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    info!("Database schema version: {version}");

    while version < MIGRATIONS.len() {
        let sql = MIGRATIONS[version];
        info!("Applying database migration v{}", version + 1);
        let tx = connection.unchecked_transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version + 1)?;
        tx.commit()?;
        version += 1;
    }
    Ok(())
}

/// Verifies that a database file has the expected schema and passes SQLite's
/// integrity check. Used before restoring backups and importing data.
pub fn validate(connection: &Connection) -> Result<()> {
    let result: String =
        connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if result != "ok" {
        return Err(crate::SoftfernError::Database(format!(
            "Integrity check failed: {result}"
        )));
    }
    let version: usize =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version == 0 || version > MIGRATIONS.len() {
        return Err(crate::SoftfernError::Database(format!(
            "Unsupported schema version: {version}"
        )));
    }
    for table in [
        "notes",
        "folders",
        "tags",
        "note_tags",
        "settings",
        "window_states",
    ] {
        let exists: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
            [table],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(crate::SoftfernError::Database(format!(
                "Missing table: {table}"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_idempotent_and_valid() {
        let conn = Connection::open_in_memory().unwrap();
        apply(&conn).unwrap();
        let version: usize = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, MIGRATIONS.len());
        apply(&conn).unwrap();
        validate(&conn).unwrap();
    }
}
