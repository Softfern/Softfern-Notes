//! Linux-specific platform notes.
//!
//! Tray support needs a GTK-compatible status notifier (AppIndicator) and a
//! D-Bus session. Startup uses XDG autostart. Both X11 and Wayland are handled
//! by Iced/winit; transparency and always-on-top may be limited by the
//! compositor and degrade gracefully.
