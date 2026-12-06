# Changelog

All notable changes to Softfern Notes are documented here. Versions follow
[Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-06

The first official Softfern Notes release and the first release built on the
published Softfern Core crates.

### Added

- Native Iced main window with a collapsible sidebar, notes list, and editor.
- Create, edit, rename, duplicate, pin, archive, restore, and delete notes.
- Debounced automatic saving with SQLite transactions and schema migrations.
- Full-text search, sorting, and list/grid views.
- Folders, coloured tags, note colours, and a recoverable trash.
- Sticky note windows with geometry persistence and always-on-top support.
- Markdown editor with a safe, native preview.
- Keyboard shortcuts, optional system tray integration, and optional launch at login.
- Import/export, local backups, and checksum verification.
- Light, dark, and system themes with an adjustable fern-green accent.
- Shared Softfern Core interface components, spacing, typography, and Hugeicons.
- Compact mode, reduced motion, and high-contrast accessibility options.
- Shared About page with repository, issue, update, and settings actions.

### Changed

- Migrated configuration storage to `softfern-config` while preserving the
  existing `config.json` location and recovery behaviour.
- Migrated the interface and icon set to `softfern-ui` and `softfern-icons`.
- Replaced local Hugeicons assets and duplicated button/icon components with
  the shared Softfern Core implementations.
- Updated application metadata, documentation, screenshots, and packaging for
  the Softfern organisation and the v0.1.0 release.
- Existing notes, settings, and database files are upgraded in place; their
  paths are unchanged.

### Fixed

- Invalid configuration files are preserved and recovered without preventing
  startup.
- Window scale, theme changes, reduced motion, and high contrast now follow the
  saved appearance settings consistently.
- Sticky windows use readable note colours in both light and dark themes.
- Updated the tray, update-check, and backup paths for the Softfern release.

### Known limitations

- Window opacity is disabled on Linux where the compositor does not support it.
- Tray integration requires a status notifier host on Linux.
- macOS tray support is experimental; the icon may not receive clicks reliably.
- macOS packages are not notarised.
- The language setting is stored, but the interface is currently English only.
