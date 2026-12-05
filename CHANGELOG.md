# Changelog

All notable changes to Softfern Notes are documented here. Versions follow [Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-05

### Added

- Native Iced main window with sidebar, notes list and editor.
- Create, edit, rename, duplicate, pin, archive, restore and delete notes.
- Debounced automatic saving with SQLite transactions and migration support.
- Search, sorting and list/grid views.
- Folders, tags, note colours and recoverable trash.
- Sticky note windows with geometry persistence and always-on-top.
- Markdown editor with a native, safe preview.
- Keyboard shortcuts, system tray and optional startup registration.
- Import/export, local backups and restore with checksums.
- Light, dark and system themes with an adjustable green accent.
- Extensive unit tests, CI workflows and release packaging.

### Known limitations

- Window opacity is disabled on Linux where the compositor does not support it.
- Tray integration requires a status notifier host on Linux.
- macOS tray support is experimental; the icon may not receive clicks reliably.
- Linux AppImage packaging is not produced yet; a portable tarball is provided instead.
- The language setting is stored but the interface is currently English only.
