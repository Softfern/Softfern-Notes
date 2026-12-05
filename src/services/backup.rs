//! Local, verifiable SQLite backups. Backups never leave the machine unless
//! the user manually copies or exports them.

use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tracing::{info, warn};

use crate::database::Database;
use crate::database::{migrations, repository};
use crate::{Result, SoftfernError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BackupInfo {
    pub file: String,
    pub created_at: i64,
    pub checksum: String,
    pub bytes: u64,
    pub schema_version: u32,
}

fn escape_sql_path(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

fn checksum(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(format!("{:x}", hasher.finalize()))
}

/// Creates a consistent backup using SQLite's `VACUUM INTO`.
pub fn create_backup(
    database_path: &Path,
    backup_dir: &Path,
    label: &str,
) -> Result<BackupInfo> {
    std::fs::create_dir_all(backup_dir)?;
    if !database_path.exists() {
        return Err(SoftfernError::Backup(
            "Database file does not exist".to_owned(),
        ));
    }

    let stamp = Utc::now().format("%Y%m%d-%H%M%S");
    let safe_label: String = label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(24)
        .collect();
    let name = format!("softfern-{stamp}-{safe_label}.db");
    let target = backup_dir.join(name);

    let source = Connection::open_with_flags(
        database_path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    let quoted = escape_sql_path(&target);
    source.execute(&format!("VACUUM INTO '{quoted}'"), [])?;
    drop(source);

    let info = inspect_backup(&target)?;
    let manifest = target.with_extension("json");
    std::fs::write(&manifest, serde_json::to_string_pretty(&info)?)?;
    info!("Created backup {}", target.display());
    Ok(info)
}

/// Opens and validates a backup file, computing its metadata.
pub fn inspect_backup(path: &Path) -> Result<BackupInfo> {
    if !path.exists() {
        return Err(SoftfernError::Backup("Backup file not found".to_owned()));
    }
    let connection =
        Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    migrations::validate(&connection)?;
    let schema_version: u32 =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    drop(connection);

    let bytes = std::fs::metadata(path)?.len();
    let file = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| SoftfernError::Backup("Invalid backup file name".to_owned()))?
        .to_owned();
    Ok(BackupInfo {
        file,
        created_at: Utc::now().timestamp_millis(),
        checksum: checksum(path)?,
        bytes,
        schema_version,
    })
}

/// Lists backups newest first. Files without a valid manifest are skipped.
pub fn list_backups(backup_dir: &Path) -> Result<Vec<BackupInfo>> {
    if !backup_dir.exists() {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    for entry in std::fs::read_dir(backup_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        match std::fs::read_to_string(&path) {
            Ok(contents) => match serde_json::from_str::<BackupInfo>(&contents) {
                Ok(info) => result.push(info),
                Err(error) => warn!("Ignoring invalid backup manifest: {error}"),
            },
            Err(error) => warn!("Could not read backup manifest: {error}"),
        }
    }
    result.sort_by_key(|info| std::cmp::Reverse(info.created_at));
    Ok(result)
}

/// Verifies that a backup file matches its recorded checksum.
pub fn verify_backup(backup_dir: &Path, info: &BackupInfo) -> Result<()> {
    let path = backup_dir.join(&info.file);
    let actual = checksum(&path)?;
    if actual != info.checksum {
        return Err(SoftfernError::Backup(format!(
            "Checksum mismatch for {}",
            info.file
        )));
    }
    inspect_backup(&path)?;
    Ok(())
}

fn attachment_path(path: &Path) -> String {
    escape_sql_path(path)
}

/// Restores notes from a validated backup. A recovery backup of the current
/// database is created first, so a failed restore never destroys live data.
pub fn restore_backup(
    database: &Database,
    backup_dir: &Path,
    backup: &BackupInfo,
) -> Result<()> {
    let source_path = backup_dir.join(&backup.file);
    verify_backup(backup_dir, backup)?;

    // Safety copy of the current state.
    create_backup(database.path(), backup_dir, "before-restore")?;

    database.with(|connection| {
        let attached = attachment_path(&source_path);
        connection.execute(
            &format!("ATTACH DATABASE '{attached}' AS restore_source"),
            [],
        )?;
        let result = (|| {
            let tx = connection.unchecked_transaction()?;
            for table in [
                "note_tags",
                "window_states",
                "notes",
                "folders",
                "tags",
                "settings",
                "meta",
            ] {
                tx.execute(&format!("DELETE FROM {table}"), [])?;
            }
            for table in [
                "folders",
                "tags",
                "notes",
                "note_tags",
                "settings",
                "window_states",
                "meta",
            ] {
                tx.execute(
                    &format!("INSERT INTO {table} SELECT * FROM restore_source.{table}"),
                    [],
                )?;
            }
            let version: u32 = connection.pragma_query_value(
                Some(rusqlite::DatabaseName::Attached("restore_source")),
                "user_version",
                |row| row.get(0),
            )?;
            tx.pragma_update(None, "user_version", version)?;
            tx.commit()?;
            Ok::<(), SoftfernError>(())
        })();
        let _ = connection.execute("DETACH DATABASE restore_source", []);
        result
    })
}

/// True when an automatic backup is due.
pub fn automatic_backup_due(
    last_backup_ms: Option<i64>,
    interval_hours: u64,
    now_ms: i64,
) -> bool {
    let Some(last) = last_backup_ms else {
        return true;
    };
    now_ms.saturating_sub(last) >= (interval_hours as i64).saturating_mul(3_600_000)
}

/// Exports a copy of the database to a user-chosen path.
pub fn copy_database_to(database: &Database, destination: &Path) -> Result<()> {
    database.with(|connection| {
        let quoted = escape_sql_path(destination);
        connection.execute(&format!("VACUUM INTO '{quoted}'"), [])?;
        Ok(())
    })
}

/// Counts active notes. Useful for backup status display.
pub fn note_count(database: &Database) -> Result<usize> {
    database.with(|connection| Ok(repository::list_notes(connection, false)?.len()))
}

pub fn backup_path(backup_dir: &Path, info: &BackupInfo) -> PathBuf {
    backup_dir.join(&info.file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Note;

    #[test]
    fn backup_and_restore_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let backup_dir = dir.path().join("backups");
        let db = Database::open(&db_path).unwrap();
        db.with(|conn| {
            repository::save_note(
                conn,
                &Note::new("Keep me", "Important content", "#F1F5EC"),
            )
        })
        .unwrap();

        let info = create_backup(&db_path, &backup_dir, "manual").unwrap();
        verify_backup(&backup_dir, &info).unwrap();
        assert_eq!(list_backups(&backup_dir).unwrap().len(), 1);

        db.with(|conn| {
            conn.execute("DELETE FROM notes", []).unwrap();
            Ok(())
        })
        .unwrap();
        assert_eq!(note_count(&db).unwrap(), 0);

        restore_backup(&db, &backup_dir, &info).unwrap();
        let notes = db.with(|conn| repository::list_notes(conn, false)).unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title, "Keep me");
        assert!(list_backups(&backup_dir).unwrap().len() >= 2);
    }

    #[test]
    fn invalid_backup_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let fake = dir.path().join("fake.db");
        std::fs::write(&fake, b"not a database").unwrap();
        assert!(inspect_backup(&fake).is_err());
    }

    #[test]
    fn automatic_backup_schedule() {
        assert!(automatic_backup_due(None, 24, 1000));
        assert!(!automatic_backup_due(Some(1000), 24, 2_000_000));
        assert!(automatic_backup_due(Some(1000), 24, 87_000_000));
    }
}
