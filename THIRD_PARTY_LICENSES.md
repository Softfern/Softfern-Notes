# Third-party notices

Softfern Notes is built from open-source components. The table below lists the direct dependencies and their licences. Full licence texts are available in each crate's published source package.

| Component | Licence | Purpose |
|---|---|---|
| iced 0.14 | MIT | Native GUI toolkit |
| iced_core / iced_widget / iced_winit | MIT | GUI primitives and windowing |
| iced_wgpu / iced_tiny_skia | MIT | Renderers |
| Hugeicons (free Stroke Rounded SVGs) | MIT | Interface icons, bundled in `assets/icons/hugeicons/` |
| rusqlite / libsqlite3-sys | MIT / SQLite public domain | Local database |
| serde / serde_json | MIT / Apache-2.0 | Configuration and export formats |
| tokio | MIT | Async runtime integration |
| tracing / tracing-subscriber / tracing-appender | MIT | Local logging |
| uuid | MIT / Apache-2.0 | Note identifiers |
| chrono | MIT / Apache-2.0 | Timestamps |
| dirs | MIT / Apache-2.0 | Platform data directories |
| rfd | MIT | Native file dialogs |
| auto-launch | MIT | Startup registration |
| tray-icon / muda | Apache-2.0 / MIT | System tray |
| ureq | MIT / Apache-2.0 | Optional update checks |
| sha2 | MIT / Apache-2.0 | Backup checksums |
| winit | Apache-2.0 | Tray event loop on Windows/Linux |
| wgpu / resvg | MIT / Apache-2.0 | Rendering and SVG stack |

## Hugeicons

The files under `assets/icons/hugeicons/` are Hugeicons free Stroke Rounded icons obtained from `https://github.com/hugeicons/hugeicons/tree/main/icons`. They are redistributed under the MIT licence reproduced in [`assets/icons/hugeicons/LICENSE.md`](assets/icons/hugeicons/LICENSE.md). Only the free collection is used; no Hugeicons Pro assets are included.

## SQLite

SQLite is in the public domain. Softova Notes uses the bundled `libsqlite3-sys` build so no system SQLite installation is required.
