<p align="center">
  <img src="https://github.com/Softfern.png?size=200" width="100" alt="Softfern" />
</p>

<h1 align="center">Softfern Notes</h1>

<p align="center">
  A lightweight, open-source desktop notes application built in Rust.
</p>

<p align="center"><em>Simple software for everyone.</em></p>

<p align="center">
  <img src="https://www.shieldcn.dev/badge/license/MIT/green" alt="MIT License">
  <img src="https://www.shieldcn.dev/badge/Rust/1.88/orange" alt="Rust 1.88+">
  <img src="https://www.shieldcn.dev/badge/platform/Windows%20%7C%20Linux%20%7C%20macOS/blue" alt="Platforms">
</p>

Softfern Notes is a private, offline-first desktop notes application written entirely in Rust. It is a calm alternative to Windows Sticky Notes and Notepad: no accounts, no telemetry, no cloud, no subscriptions, and no web runtime.

The interface is built with the shared [Softfern Core](https://github.com/Softfern/Softfern-Core) design system, so it uses the same fern-green accent, typography, spacing, controls, and Hugeicons as other Softfern applications.

## Features

- Three-pane native interface: collapsible sidebar, notes list, and editor.
- Create, rename, duplicate, pin, archive, and delete notes with a recoverable trash.
- Debounced automatic saving to a local SQLite database.
- Full-text search across note titles and bodies, with sorting and list/grid views.
- Folders and coloured tags with per-folder note counts.
- Sticky note windows with saved geometry, always-on-top, and configurable opacity.
- Markdown editor with a safe, native preview (headings, lists, checklists, code, quotes, links, and dividers).
- Undo/redo, find and replace, configurable fonts, and word and character counters.
- Import and export of `.txt`, `.md`, and `.json` files, plus local verified backups.
- Light, dark, and system themes, adjustable accent, compact mode, reduced motion, and high contrast.
- Customisable keyboard shortcuts and an optional system tray.
- Works completely offline. Network access happens only when you explicitly check for updates or open a configured repository link.

## Screenshots

Genuine screenshots captured from the v0.1.0 release build on Windows:

| Main window (light) | Main window (dark) | Settings | Sticky note |
|---|---|---|---|
| ![Main window light](docs/screenshots/main-light.png) | ![Main window dark](docs/screenshots/main-dark.png) | ![Settings](docs/screenshots/settings.png) | ![Sticky note](docs/screenshots/sticky.png) |

See [`docs/screenshots`](docs/screenshots) for details. This repository does not include mock-ups or synthetic interface images.

## Installation

Download a package for your platform from the [Releases](https://github.com/Softfern/Softfern-Notes/releases) page, or build from source.

| Platform | Packages |
|---|---|
| Windows 10/11 (x64) | `softfern-notes-windows-x86_64.exe` (standalone), `softfern-notes-windows-x86_64-portable.zip`, `softfern-notes-windows-x86_64-setup.exe` (installer) |
| Linux (x64, X11/Wayland) | `softfern-notes-linux-x86_64.tar.gz`, `softfern-notes-linux-x86_64.AppImage` (GTK 3 required) |
| macOS 12+ (Apple silicon) | `softfern-notes-macos-aarch64.app.zip` |
| macOS 12+ (Intel) | `softfern-notes-macos-x86_64.app.zip` |

Every package is built from the tagged release and accompanied by a SHA-256 checksum. See [docs/INSTALLATION.md](docs/INSTALLATION.md) for detailed instructions and verification steps.

The macOS packages are not notarised. On first launch, right-click the application and choose **Open**, or remove the quarantine attribute:

```bash
xattr -dr com.apple.quarantine "/Applications/Softfern Notes.app"
```

## Building from source

Requirements: stable Rust 1.88 or newer and a C toolchain for the bundled SQLite library.

```bash
git clone https://github.com/Softfern/Softfern-Notes
cd Softfern-Notes
cargo build --release
cargo test --all-features
```

The executable is `target/release/softfern-notes` (`softfern-notes.exe` on Windows).

On Linux, system tray support requires GTK 3 development libraries and a status notifier host:

```bash
sudo apt-get install libgtk-3-dev libayatana-appindicator3-dev libxdo-dev
```

Where these are unavailable, Softfern Notes still runs normally; the tray icon is disabled and the reason is logged.

## Technology

- **Rust** and **Iced 0.14** for the native GUI.
- **Softfern Core 0.1.0** for the design system, Hugeicons, configuration storage, and shared application metadata.
- **SQLite** via **rusqlite** for local storage.
- **serde**, **tokio**, **tracing**, and **ureq** for configuration, async work, logging, and optional update checks.

No Electron, Tauri, React, HTML, CSS, JavaScript, or WebView is used anywhere.

## Data and privacy

All notes, settings, logs, and backups live under your operating system's application data directory (`softfern-notes`). Existing `config.json` and `softfern-notes.db` files are migrated in place, so upgrading does not move or reset your data.

Softfern Notes contains no analytics, telemetry, adverts, tracking, accounts, or paid features. Backups never leave the machine unless you copy them yourself.

## Platform support and limitations

- Keyboard shortcuts work while a Softfern Notes window has focus; system-wide global shortcuts are not registered.
- Window opacity is applied to sticky windows on Windows and macOS. Linux compositors vary, so opacity is disabled there.
- Linux tray support requires a GTK-compatible status notifier host. Without one the icon is skipped and the reason is logged.
- macOS tray click handling is experimental. All other features work normally.
- The interface is currently English only; the language setting is stored for future translations.

See [docs/PLATFORMS.md](docs/PLATFORMS.md) for the support matrix and release packaging details.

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

Softfern Notes is released under the [MIT License](LICENSE). Copyright 2026 Softfern.

The interface uses [Softfern Core](https://github.com/Softfern/Softfern-Core) and the free [Hugeicons](https://hugeicons.com/) Stroke Rounded icon set bundled by `softfern-icons`. Hugeicons is a trademark of HLAB UX WEB DESIGN CO LLC. Only the free icon collection is used; no Hugeicons Pro assets are included.

Third-party dependency notices are collected in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
