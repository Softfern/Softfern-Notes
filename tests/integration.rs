//! End-to-end tests that exercise the public library API the same way the UI
//! does: through the database wrapper and the service layer.

use softfern_notes::config::Config;
use softfern_notes::database::Database;
use softfern_notes::database::repository;
use softfern_notes::models::{Folder, Note, Tag};
use softfern_notes::services::backup;
use softfern_notes::services::export::{self, ExportFormat};
use softfern_notes::services::import;

#[test]
fn note_lifecycle_and_organization() {
    let db = Database::in_memory().unwrap();
    db.with(|conn| {
        let folder = Folder::new("Personal", "#E7EFE2");
        let tag = Tag::new(" ideas ", "#DCEBD9");
        repository::save_folder(conn, &folder)?;
        repository::save_tag(conn, &tag)?;

        let mut note = Note::new("Trip", "Pack a camera", "#F1F5EC");
        note.folder_id = Some(folder.id.clone());
        note.tags = vec![tag.id.clone()];
        repository::save_note(conn, &note)?;

        assert_eq!(repository::list_notes(conn, false)?.len(), 1);
        assert_eq!(repository::search_notes(conn, "camera")?.len(), 1);
        assert_eq!(repository::notes_in_folder(conn, &folder.id)?.len(), 1);
        assert_eq!(repository::notes_with_tag(conn, &tag.id)?.len(), 1);

        let copy = repository::duplicate_note(conn, &note.id)?.unwrap();
        assert_eq!(repository::list_notes(conn, false)?.len(), 2);

        repository::trash_note(conn, &note.id)?;
        assert_eq!(repository::list_notes(conn, true)?.len(), 2);
        assert_eq!(repository::list_notes(conn, false)?.len(), 1);
        repository::restore_note(conn, &note.id)?;
        assert_eq!(repository::list_notes(conn, false)?.len(), 2);

        repository::permanently_delete_note(conn, &copy.id)?;
        assert_eq!(repository::list_notes(conn, false)?.len(), 1);
        Ok(())
    })
    .unwrap();
}

#[test]
fn export_import_roundtrip_preserves_content() {
    let dir = tempfile::tempdir().unwrap();
    let source = vec![
        Note::new("First", "Alpha content", "#ABCDEF"),
        Note::new("Second", "**Beta** content", "#F1F5EC"),
    ];
    let path = dir.path().join("notes.json");
    export::export_notes(&source, &path, ExportFormat::Json).unwrap();
    let imported = import::import_file(&path).unwrap();
    assert_eq!(imported.len(), 2);
    assert_eq!(imported[0].title, "First");
    assert_eq!(imported[1].content, "**Beta** content");
    assert_ne!(imported[0].id, source[0].id);
}

#[test]
fn backup_restore_preserves_notes_and_creates_recovery_copy() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("app.db");
    let backup_dir = dir.path().join("backups");
    let db = Database::open(&db_path).unwrap();
    db.with(|conn| {
        repository::save_note(conn, &Note::new("Backup me", "content", "#F1F5EC"))
    })
    .unwrap();

    let info = backup::create_backup(&db_path, &backup_dir, "test").unwrap();
    backup::verify_backup(&backup_dir, &info).unwrap();
    db.with(|conn| {
        conn.execute_batch("DELETE FROM notes")?;
        Ok(())
    })
    .unwrap();
    assert_eq!(backup::note_count(&db).unwrap(), 0);

    backup::restore_backup(&db, &backup_dir, &info).unwrap();
    let notes = db.with(|conn| repository::list_notes(conn, false)).unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].title, "Backup me");
    assert!(backup::list_backups(&backup_dir).unwrap().len() >= 2);
}

#[test]
fn config_defaults_are_usable() {
    let config = Config::default();
    assert!(config.general.autosave_ms >= 200);
    assert_eq!(config.general.default_title, "Untitled note");
    assert!(config.shortcuts.contains_key("new_note"));
    assert_eq!(
        config.shortcuts["new_note"],
        softfern_notes::shortcuts::canonical_combo("Ctrl+N").unwrap()
    );
}
