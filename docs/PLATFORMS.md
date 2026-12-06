# Platform support

Softfern Notes v0.1.0 targets the current desktop releases of Windows, Linux,
and macOS. The application is written entirely in Rust with Iced and does not
embed a browser engine.

## Support matrix

| Capability | Windows 10/11 x64 | Linux x64 | macOS 12+ |
|---|---|---|---|
| Main window, editor, search, folders, tags | Yes | Yes | Yes |
| Sticky windows and saved geometry | Yes | Yes | Yes |
| Always-on-top sticky windows | Yes | Compositor dependent | Yes |
| Sticky window opacity | Yes | Disabled | Yes |
| System tray | Yes | Requires a status notifier host | Experimental |
| Launch at login | Yes | Desktop dependent | Yes |
| Native file dialogs | Yes | Yes | Yes |
| Light, dark, and system themes | Yes | Yes | Yes |
| High contrast and reduced motion | Yes | Yes | Yes |
| Offline use | Yes | Yes | Yes |

## Release packages

The release workflow builds the following formats on version tags:

- Windows: standalone `.exe`, portable `.zip`, and Inno Setup installer.
- Linux: portable `.tar.gz` and AppImage. The AppImage requires GTK 3 on the
  host and FUSE, or the `--appimage-extract-and-run` option.
- macOS: `.app.zip` for Apple silicon and Intel.
- SHA-256 checksum files for each platform.

Only formats that build successfully in the workflow are attached to the
release. If a platform build fails, the release notes and download table will
not claim that package.

## Known limitations

- Global system-wide shortcuts are not registered. Shortcuts work while a
  Softfern Notes window has focus.
- Linux window opacity is disabled because support varies between compositors
  and can make notes unreadable.
- Linux tray integration depends on a GTK-compatible status notifier host.
  Without one, the tray icon is skipped and the reason is written to the log.
- macOS tray click handling is experimental. The tray menu remains available,
  and all other features work normally.
- The interface is currently English only. The language preference is stored
  for future translations.
- macOS packages are not notarised. See the installation guide for the
  first-launch steps.

## Data locations

| Platform | Data directory |
|---|---|
| Windows | `%APPDATA%\softfern-notes` |
| Linux | `$XDG_DATA_HOME/softfern-notes` or `~/.local/share/softfern-notes` |
| macOS | `~/Library/Application Support/softfern-notes` |

The database is `softfern-notes.db`, settings are in `config.json`, and logs
are written to `logs/softfern-notes.log`.
