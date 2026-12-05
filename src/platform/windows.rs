//! Windows-specific platform notes.
//!
//! Startup registration uses the per-user registry key through `auto-launch`.
//! Tray integration uses the Win32 shell notification area. Window opacity and
//! always-on-top are supported through Iced's winit backend.
