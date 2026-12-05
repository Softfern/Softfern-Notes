//! System tray integration.
//!
//! The tray icon runs on its own OS message loop in a background thread so it
//! never interferes with Iced's event loop. Menu clicks are forwarded through
//! a standard channel and drained by the application's lightweight 300 ms
//! tick subscription.

use std::sync::mpsc::{self, Receiver, Sender};

use tracing::{info, warn};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
use tray_icon::{Icon, TrayIconBuilder};

use crate::platform;

const MENU_ITEMS: &[(&str, &str)] = &[
    ("open", "Open Softfern Notes"),
    ("new", "Create note"),
    ("sticky", "Create sticky note"),
    ("show", "Show all sticky notes"),
    ("hide", "Hide all sticky notes"),
    ("settings", "Settings"),
    ("quit", "Quit Softfern Notes"),
];

/// Starts the tray icon and returns the menu-event receiver.
pub fn start() -> Option<Receiver<String>> {
    if !platform::tray_supported() {
        info!("System tray is not supported on this platform");
        return None;
    }

    let (sender, receiver): (Sender<String>, Receiver<String>) = mpsc::channel();
    let handler = sender.clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let _ = handler.send(event.id().0.clone());
    }));

    std::thread::Builder::new()
        .name("softfern-tray".to_owned())
        .spawn(move || {
            if let Err(error) = run_tray() {
                warn!("System tray unavailable: {error}");
            }
        })
        .ok()?;
    Some(receiver)
}

fn run_tray() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    gtk::init().map_err(|error| format!("GTK initialization failed: {error}"))?;

    let menu = build_menu()?;
    let rgba = platform::app_icon(32);
    let icon = Icon::from_rgba(rgba, 32, 32)
        .map_err(|error| format!("Tray icon creation failed: {error}"))?;
    let tray = TrayIconBuilder::new()
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_tooltip("Softfern Notes — Simple software for everyone.")
        .build()
        .map_err(|error| format!("Tray registration failed: {error}"))?;

    info!("System tray icon created");
    run_message_loop();
    drop(tray);
    Ok(())
}

fn build_menu() -> Result<Menu, String> {
    let menu = Menu::new();
    for (id, label) in MENU_ITEMS {
        let item = MenuItem::with_id(MenuId::new(*id), *label, true, None);
        menu.append(&item)
            .map_err(|error| format!("Could not build tray menu: {error}"))?;
    }
    Ok(menu)
}

#[cfg(windows)]
fn run_message_loop() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, MSG, TranslateMessage,
    };
    unsafe {
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

#[cfg(target_os = "linux")]
fn run_message_loop() {
    gtk::main();
}

#[cfg(target_os = "macos")]
fn run_message_loop() {
    // macOS delivers tray events on the main run loop. Keeping the icon alive
    // on a background thread is not reliable; the application still works and
    // tray behaviour is documented as a platform limitation.
    loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn run_message_loop() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_actions_are_unique() {
        let mut ids = std::collections::HashSet::new();
        for (id, _) in MENU_ITEMS {
            assert!(ids.insert(*id));
        }
        assert!(ids.contains("quit"));
    }
}
