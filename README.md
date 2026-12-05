<p align="center">
  <img src="assets/logo/softfern-notes.svg" alt="Softfern Notes logo" width="96" height="96">
</p>

<h1 align="center">Softfern Notes</h1>

<p align="center"><em>Simple software for everyone.</em></p>

<p align="center">
  <img src="https://www.shieldcn.dev/badge/license/MIT/green" alt="MIT License">
  <img src="https://www.shieldcn.dev/badge/Rust/1.88/orange" alt="Rust 1.88+">
  <img src="https://www.shieldcn.dev/badge/platform/Windows%20%7C%20Linux%20%7C%20macOS/blue" alt="Platforms">
</p>

Softfern Notes is a modern, lightweight and completely open-source desktop notes application written entirely in Rust. It is a private, offline-first alternative to Windows Sticky Notes and Notepad: no accounts, no telemetry, no cloud, no subscriptions.

## Features

- Three-pane native interface: collapsible sidebar, notes list and editor.
- Create, rename, duplicate, pin, archive and delete notes with a recoverable trash.
- Debounced automatic saving to a local SQLite database.
- Full-text search across note titles and bodies, with sorting and list/grid views.
- Folders and coloured tags with per-folder note counts.
- Sticky note windows with saved geometry, always-on-top and configurable opacity.
- Markdown editor with a safe, native preview (headings, lists, checklists, code, quotes, links and dividers).
- Undo/redo, find and replace, configurable fonts, word and character counters.
- Import and export of `.txt`, `.md` and `.json` files; local verified backups.
- Light, dark and system themes with a subtle green accent.
- Customisable keyboard shortcuts and an optional system tray.
- Works completely offline. Network access happens only when you explicitly check for updates or open a configured repository link.

## Screenshots

Real screenshots captured from a release build:

| Main window | Notes list | Settings | Sticky note |
|---|---|---|---|
| ![Main window](docs/screenshots/main-light.png) | ![Notes list](docs/screenshots/notes.png) | ![Settings](docs/screenshots/settings.png) | ![Sticky note](docs/screenshots/sticky.png) |

More platform screenshots will be added in [`docs/screenshots`](docs/screenshots). This repository does not include mock-ups or synthetic interface images.

## Installation

Download a release package for your platform from the Releases page, or build from source.

| Platform | Package |
|---|---|
| Windows 10/11 | `softfern-notes-x86_64-pc-windows-msvc.zip` (portable) or `.exe` installer artifact |
| Linux (X11/Wayland) | `softfern-notes-x86_64-unknown-linux-gnu.tar.gz` |
| macOS | `softfern-notes-x86_64-apple-darwin.app.zip` |

All binaries are built from tagged semantic versions and accompanied by SHA-256 checksums.

## Building from source

Requirements: stable Rust 1.88 or newer and a C toolchain for the bundled SQLite library.

```bash
git clone https://github.com/Softfern/Softfern-Notes
cd softfern-notes
cargo build --release
cargo test --all-features
```

The executable is `target/release/softfern-notes` (`softfern-notes.exe` on Windows).

On Linux, system tray support requires GTK 3 development libraries and a status notifier host:

```bash
sudo apt-get install libgtk-3-dev libayatana-appindicator3-dev libxdo-dev
```

Where these are unavailable, Softfern Notes still runs normally; the tray icon is simply disabled and logged.

## Technology

- **Rust** and **Iced 0.14** for the native GUI
- **Hugeicons** Stroke Rounded SVGs, bundled locally and rendered natively
- **SQLite** via **rusqlite** for local storage
- **serde**, **tokio**, **tracing** and **ureq** for configuration, async work, logging and optional update checks

No Electron, Tauri, React, HTML, CSS, JavaScript or WebView is used anywhere.

## Platform limitations

- Keyboard shortcuts work while a Softfern Notes window has focus; system-wide global shortcuts are not registered.
- Window opacity is applied to sticky windows on Windows and macOS. Linux compositors vary, so opacity is disabled there.
- Linux tray support requires a GTK-compatible status notifier host. Without one the icon is skipped and the reason is logged.
- macOS tray click handling is experimental. All other features work normally.
- The interface is currently English only; the language setting is stored for future translations.
- Release packages include a Linux tarball; AppImage packaging has not been added yet.

## Data and privacy

All notes, settings and backups live under your operating system's application data directory (`softfern-notes`). Softfern Notes contains no analytics, telemetry, adverts, tracking, accounts or paid features. Backups never leave the machine unless you copy them yourself.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before opening a pull request. Please report bugs with the issue template and report security concerns privately as described in [SECURITY.md](SECURITY.md).

Development checks:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
```

## Attribution and license

Softfern Notes is released under the [MIT License](LICENSE).

Icons are [Hugeicons](https://hugeicons.com/) free Stroke Rounded icons, used under the [MIT License](assets/icons/hugeicons/LICENSE.md). Hugeicons is a trademark of HLAB UX WEB DESIGN CO LLC. This project uses only the free collection and does not include any Hugeicons Pro assets.

Third-party dependency notices are collected in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
