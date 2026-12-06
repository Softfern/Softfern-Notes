# Installation

Softfern Notes v0.1.0 is distributed from the official
[GitHub Releases](https://github.com/Softfern/Softfern-Notes/releases) page.
Choose the package that matches your operating system and processor.

## Windows 10/11 (x64)

Three Windows packages are published:

- `softfern-notes-windows-x86_64.exe` — standalone executable. Place it in a
  folder of your choice and run it directly.
- `softfern-notes-windows-x86_64-portable.zip` — the executable together with
  the licence and documentation. Extract the archive before running it.
- `softfern-notes-windows-x86_64-setup.exe` — per-user installer with Start
  menu and optional desktop shortcuts.

The application stores data in `%APPDATA%\softfern-notes`. The portable build
uses the same data directory, so it is not a separate profile.

Windows SmartScreen may warn about an unsigned build. Choose **More info** and
**Run anyway** only after verifying the SHA-256 checksum below.

## Linux (x64)

Two Linux packages are published:

- `softfern-notes-linux-x86_64.tar.gz` — portable binary with licence and
  documentation.
- `softfern-notes-linux-x86_64.AppImage` — portable application image. It
  requires GTK 3 to be installed on the host. If FUSE is unavailable, run it
  with `./softfern-notes-linux-x86_64.AppImage --appimage-extract-and-run`.

The application requires GTK 3 and a working X11 or Wayland session. System
tray support additionally requires a status notifier host. If no tray host is
available, Softfern Notes runs normally without a tray icon.

Data is stored in `$XDG_DATA_HOME/softfern-notes`, which defaults to
`~/.local/share/softfern-notes`.

## macOS 12 or newer

- Apple silicon: `softfern-notes-macos-aarch64.app.zip`
- Intel: `softfern-notes-macos-x86_64.app.zip`

Extract the archive and move **Softfern Notes.app** to `/Applications`.
The builds are not notarised by Apple. On first launch, right-click the app,
choose **Open**, and confirm. Alternatively remove the quarantine flag:

```bash
xattr -dr com.apple.quarantine "/Applications/Softfern Notes.app"
```

Data is stored in `~/Library/Application Support/softfern-notes`.

## Verify downloads

Each platform has a matching `.sha256` file. From the directory containing the
downloaded files:

```bash
# Linux and macOS
shasum -a 256 -c softfern-notes-linux-x86_64.sha256
```

On Windows PowerShell:

```powershell
Get-FileHash -Algorithm SHA256 .\softfern-notes-windows-x86_64.exe
```

Compare the result with the matching line in the published checksum file. Do
not install a package if the checksum does not match.

## Upgrading from an earlier development build

The v0.1.0 release keeps the existing data paths and database format. Back up
`config.json` and `softfern-notes.db` before upgrading if you want an extra
safety copy. Invalid or outdated configuration files are recovered
automatically, and the original file is preserved with a `.corrupt-*` suffix.

## Building from source

See the [README](../README.md#building-from-source) for toolchain requirements
and platform dependencies.
