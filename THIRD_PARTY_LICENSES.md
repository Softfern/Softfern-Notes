# Third-party notices

Softfern Notes is built from open-source components. The table below lists the
direct dependencies and their licences. Full licence texts are available in
each crate's published source package and in the repository of the component.

| Component | Licence | Purpose |
|---|---|---|
| softfern-core 0.1.0 | MIT | Shared Softfern application metadata and re-exports |
| softfern-ui 0.1.0 | MIT | Shared Softfern design system and widgets |
| softfern-icons 0.1.0 | MIT | Hugeicons Stroke Rounded icon set for Iced |
| softfern-config 0.1.0 | MIT | Configuration persistence and recovery |
| iced 0.14 | MIT | Native GUI toolkit |
| iced_core / iced_widget / iced_winit | MIT | GUI primitives and windowing |
| iced_wgpu / iced_tiny_skia | MIT | Renderers |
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

## Softfern Core

`softfern-core`, `softfern-ui`, `softfern-icons`, and `softfern-config` are
published by the Softfern organisation at
`https://github.com/Softfern/Softfern-Core` and are used under the MIT licence:

```text
MIT License

Copyright (c) 2026 Softfern

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Hugeicons

The Stroke Rounded icons are provided by the free
[Hugeicons](https://hugeicons.com/) collection and are bundled with
`softfern-icons`; the application no longer stores a duplicate icon set under
`assets/`. They are redistributed under the MIT licence. Hugeicons is a
trademark of HLAB UX WEB DESIGN CO LLC. Only the free collection is used; no
Hugeicons Pro assets are included.

## SQLite

SQLite is in the public domain. Softfern Notes uses the bundled
`libsqlite3-sys` build, so no system SQLite installation is required.
