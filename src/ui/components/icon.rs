//! Centralised Hugeicons loader.
//!
//! Every icon in Softfern Notes is a locally bundled Hugeicons "Stroke
//! Rounded" SVG (MIT licensed). Icons are embedded into the binary as bytes
//! and cached by Iced through `Handle::from_memory`; no network access and no
//! duplicated SVG loading code anywhere else in the application.

use iced::widget::svg::{self, Handle};
use iced::{Color, Element};

macro_rules! icon_set {
    ($(($variant:ident, $file:literal)),* $(,)?) => {
        /// All icons used by the application.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Icon {
            $($variant),*
        }

        impl Icon {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            pub fn handle(self) -> Handle {
                match self {
                    $(Self::$variant => Handle::from_memory(
                        include_bytes!(concat!(
                            env!("CARGO_MANIFEST_DIR"),
                            "/assets/icons/hugeicons/",
                            $file
                        )).as_slice()
                    )),*
                }
            }

            pub fn name(self) -> &'static str {
                match self { $(Self::$variant => stringify!($variant)),* }
            }
        }
    };
}

icon_set![
    (NewNote, "note-add.svg"),
    (Add, "add-01.svg"),
    (Edit, "pencil.svg"),
    (EditAlternate, "edit-01.svg"),
    (Delete, "delete-01.svg"),
    (Trash, "trash.svg"),
    (Search, "search-01.svg"),
    (Folder, "folder-01.svg"),
    (FolderAdd, "folder-add.svg"),
    (FolderOpen, "folder-open.svg"),
    (Tag, "tag-01.svg"),
    (Pin, "pin.svg"),
    (Archive, "archive-01.svg"),
    (ArchiveRestore, "archive-restore.svg"),
    (Settings, "settings-01.svg"),
    (Import, "download-01.svg"),
    (Export, "upload-01.svg"),
    (Undo, "undo.svg"),
    (Redo, "redo.svg"),
    (Light, "sun-01.svg"),
    (Dark, "moon.svg"),
    (System, "computer.svg"),
    (List, "list.svg"),
    (Grid, "grid.svg"),
    (Menu, "menu-01.svg"),
    (More, "more-horizontal.svg"),
    (Dots, "more.svg"),
    (Preview, "eye.svg"),
    (HidePreview, "eye-off.svg"),
    (Bold, "bold.svg"),
    (Italic, "italic.svg"),
    (Link, "link.svg"),
    (Checklist, "task-01.svg"),
    (Copy, "copy.svg"),
    (Clock, "clock-01.svg"),
    (Save, "save.svg"),
    (Alert, "alert-circle.svg"),
    (Info, "information-circle.svg"),
    (Note, "note.svg"),
    (NoteAlternate, "note-01.svg"),
    (Sticky, "app-window.svg"),
    (OnTop, "bring-to-front.svg"),
    (SidebarLeft, "sidebar-left.svg"),
    (SidebarRight, "sidebar-right.svg"),
    (Refresh, "refresh.svg"),
    (Github, "github.svg"),
    (Keyboard, "keyboard.svg"),
    (Database, "database.svg"),
    (Palette, "palette.svg"),
    (Back, "arrow-left-01.svg"),
    (Forward, "arrow-right-01.svg"),
    (File, "file-01.svg"),
    (Lock, "lock.svg"),
    (History, "history.svg"),
    (Close, "cross.svg"),
    (Check, "check.svg"),
    (CheckCircle, "circle-check.svg"),
    (ArrowUp, "arrow-up-01.svg"),
    (ArrowDown, "arrow-down-01.svg"),
    (ChevronDown, "chevron-down.svg"),
    (ChevronUp, "chevron-up.svg"),
    (Filter, "filter.svg"),
    (Quote, "quote.svg"),
    (Code, "code.svg"),
    (Strike, "strikethrough.svg"),
    (Text, "text.svg"),
    (Expand, "expand.svg"),
    (Minimize, "minimize.svg"),
    (Sparkles, "sparkles.svg"),
];

/// Renders a stroke-rounded icon at `size` logical pixels using `color`.
/// The SVG's intrinsic colour is ignored by Iced's colour filter, which makes
/// the icon automatically theme-aware.
pub fn view<'a, Message>(icon: Icon, size: u16, color: Color) -> Element<'a, Message> {
    iced::widget::svg(icon.handle())
        .width(f32::from(size))
        .height(f32::from(size))
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_distinct_and_loadable() {
        let mut names = std::collections::HashSet::new();
        for icon in Icon::ALL {
            assert!(names.insert(icon.name()));
            let handle = icon.handle();
            assert_eq!(handle, icon.handle(), "handles must be cached by content");
        }
    }

    #[test]
    fn stroke_width_is_consistent() {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/icons/hugeicons");
        let mut count = 0;
        for entry in std::fs::read_dir(directory).expect("icon assets") {
            let path = entry.expect("icon entry").path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("svg") {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("readable SVG");
            assert!(
                source.contains("stroke-width=\"1.5\""),
                "{}",
                path.display()
            );
            count += 1;
        }
        assert!(count >= Icon::ALL.len());
    }
}
