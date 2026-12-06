//! Keyboard shortcut definitions, parsing and matching.
//!
//! Shortcuts are stored as human-readable strings (`"Ctrl+Shift+N"`) so they
//! can be edited in Settings and displayed in menus and tooltips.

use std::collections::BTreeMap;

use iced::keyboard::{Key, Modifiers, key};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Action {
    NewNote,
    NewSticky,
    Save,
    Search,
    FindReplace,
    Undo,
    Redo,
    SelectAll,
    Bold,
    Italic,
    ToggleOnTop,
    CloseWindow,
    Settings,
    Quit,
    Escape,
}

impl Action {
    pub const fn id(self) -> &'static str {
        match self {
            Self::NewNote => "new_note",
            Self::NewSticky => "new_sticky",
            Self::Save => "save",
            Self::Search => "search",
            Self::FindReplace => "find_replace",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::SelectAll => "select_all",
            Self::Bold => "bold",
            Self::Italic => "italic",
            Self::ToggleOnTop => "toggle_on_top",
            Self::CloseWindow => "close_window",
            Self::Settings => "settings",
            Self::Quit => "quit",
            Self::Escape => "escape",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::NewNote => "New note",
            Self::NewSticky => "New sticky note",
            Self::Save => "Save note",
            Self::Search => "Search notes",
            Self::FindReplace => "Find and replace",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::SelectAll => "Select all",
            Self::Bold => "Bold (Markdown)",
            Self::Italic => "Italic (Markdown)",
            Self::ToggleOnTop => "Toggle always-on-top",
            Self::CloseWindow => "Close window",
            Self::Settings => "Open settings",
            Self::Quit => "Quit application",
            Self::Escape => "Close menus and dialogs",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[
            Self::NewNote,
            Self::NewSticky,
            Self::Save,
            Self::Search,
            Self::FindReplace,
            Self::Undo,
            Self::Redo,
            Self::SelectAll,
            Self::Bold,
            Self::Italic,
            Self::ToggleOnTop,
            Self::CloseWindow,
            Self::Settings,
            Self::Quit,
            Self::Escape,
        ]
    }
}

/// Default shortcuts. `Cmd` is used on macOS when displayed; internally the
/// primary modifier is resolved through `Modifiers::command()`.
pub fn defaults() -> BTreeMap<String, String> {
    let primary = if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Ctrl"
    };
    let pairs = [
        (Action::NewNote, format!("{primary}+N")),
        (Action::NewSticky, format!("{primary}+Shift+N")),
        (Action::Save, format!("{primary}+S")),
        (Action::Search, format!("{primary}+F")),
        (Action::FindReplace, format!("{primary}+H")),
        (Action::Undo, format!("{primary}+Z")),
        (Action::Redo, format!("{primary}+Y")),
        (Action::SelectAll, format!("{primary}+A")),
        (Action::Bold, format!("{primary}+B")),
        (Action::Italic, format!("{primary}+I")),
        (Action::ToggleOnTop, format!("{primary}+Shift+P")),
        (Action::CloseWindow, format!("{primary}+W")),
        (Action::Settings, format!("{primary}+,")),
        (Action::Quit, format!("{primary}+Q")),
        (Action::Escape, "Escape".to_owned()),
    ];
    pairs
        .into_iter()
        .map(|(action, combo)| (action.id().to_owned(), combo))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Parsed {
    primary: bool,
    shift: bool,
    alt: bool,
    key: String,
}

fn parse(combo: &str) -> Option<Parsed> {
    let parts: Vec<&str> = combo.split('+').map(str::trim).collect();
    if parts.is_empty() {
        return None;
    }
    let mut primary = false;
    let mut shift = false;
    let mut alt = false;
    let mut key = None;
    for part in parts {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "cmd" | "command" if !primary => primary = true,
            "shift" if !shift => shift = true,
            "alt" | "option" if !alt => alt = true,
            other if key.is_none() && !other.is_empty() => {
                key = Some(if other.chars().count() == 1 {
                    other.to_ascii_uppercase()
                } else {
                    normalize_named_key(other)
                })
            }
            _ => return None,
        }
    }
    Some(Parsed {
        primary,
        shift,
        alt,
        key: key?,
    })
}

fn normalize_named_key(key: &str) -> String {
    for named in [
        "escape",
        "enter",
        "tab",
        "backspace",
        "delete",
        "space",
        "up",
        "down",
        "left",
        "right",
        "home",
        "end",
        "pageup",
        "pagedown",
    ] {
        if key.eq_ignore_ascii_case(named) {
            let mut chars = named.chars();
            let first = chars.next().unwrap_or_default().to_ascii_uppercase();
            return format!("{first}{}", chars.as_str());
        }
    }
    key.to_owned()
}

/// Returns a normalized string, or `None` for an invalid combination.
pub fn canonical_combo(combo: &str) -> Option<String> {
    let parsed = parse(combo)?;
    let mut result = String::new();
    if parsed.primary {
        result.push_str(if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        });
    }
    if parsed.shift {
        result.push_str("+Shift");
    }
    if parsed.alt {
        result.push_str("+Alt");
    }
    if !result.is_empty() {
        result.push('+');
    }
    result.push_str(&parsed.key);
    Some(result)
}

/// Converts an Iced keyboard event into the same canonical representation.
pub fn combo_from_event(
    key: &Key,
    physical_key: key::Physical,
    modifiers: Modifiers,
) -> Option<String> {
    let key_text = match key.to_latin(physical_key) {
        Some(character) => character.to_ascii_uppercase().to_string(),
        None => match key {
            Key::Named(named) => named_label(*named)?.to_owned(),
            Key::Character(text) => text.to_ascii_uppercase().to_string(),
            Key::Unidentified => return None,
        },
    };

    let mut combo = String::new();
    if modifiers.command() {
        combo.push_str(if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        });
    }
    if modifiers.shift() {
        combo.push_str("+Shift");
    }
    if modifiers.alt() {
        combo.push_str("+Alt");
    }
    if modifiers.logo() && !cfg!(target_os = "macos") {
        combo.push_str("+Win");
    }
    if !combo.is_empty() {
        combo.push('+');
    }
    combo.push_str(&key_text);
    Some(combo)
}

fn named_label(named: key::Named) -> Option<&'static str> {
    use key::Named;
    match named {
        Named::Escape => Some("Escape"),
        Named::Enter => Some("Enter"),
        Named::Tab => Some("Tab"),
        Named::Backspace => Some("Backspace"),
        Named::Delete => Some("Delete"),
        Named::Space => Some("Space"),
        Named::ArrowUp => Some("Up"),
        Named::ArrowDown => Some("Down"),
        Named::ArrowLeft => Some("Left"),
        Named::ArrowRight => Some("Right"),
        _ => None,
    }
}

/// Returns the action bound to a keyboard event, if any.
pub fn action_for_event(
    bindings: &BTreeMap<String, String>,
    key: &Key,
    physical_key: key::Physical,
    modifiers: Modifiers,
) -> Option<Action> {
    let combo = combo_from_event(key, physical_key, modifiers)?;
    Action::all()
        .iter()
        .find(|action| {
            bindings
                .get(action.id())
                .and_then(|bound| canonical_combo(bound))
                .as_deref()
                == Some(combo.as_str())
        })
        .copied()
}

pub fn combo_for(bindings: &BTreeMap<String, String>, action: Action) -> String {
    bindings
        .get(action.id())
        .cloned()
        .unwrap_or_else(|| defaults()[action.id()].clone())
}

/// Validates a combo for editing. Function keys are intentionally not
/// supported so that strings stay simple and portable.
pub fn validate(combo: &str) -> bool {
    canonical_combo(combo).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_canonical() {
        let map = defaults();
        assert_eq!(map.len(), Action::all().len());
        for combo in map.values() {
            assert_eq!(canonical_combo(combo).as_deref(), Some(combo.as_str()));
        }
    }

    #[test]
    fn parsing_rejects_garbage() {
        assert!(validate("Ctrl+N"));
        assert!(validate("Ctrl+Shift+P"));
        assert!(validate("Escape"));
        assert!(!validate(""));
        assert!(!validate("Ctrl+"));
        assert!(!validate("Ctrl+Shift+Alt+Whatever+Else"));
    }
}
