//! Trash view with recovery and permanent deletion.

use iced::widget::{column, row, scrollable, text};
use iced::{Element, Length};

use crate::app::{DialogKind, Message};
use crate::themes::ButtonKind;
use crate::ui::components::button::label_button;
use crate::ui::components::note_card;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let trashed: Vec<_> = state.notes.iter().filter(|note| note.deleted).collect();
    if trashed.is_empty() {
        return super::archive::empty(palette, "Trash is empty");
    }

    let mut list = column![].spacing(4).padding(12);
    list = list.push(
        row![
            label_button(
                "Empty trash",
                None,
                palette,
                ButtonKind::Danger,
                Some(Message::EmptyTrash),
            ),
            text(format!("{} note(s)", trashed.len()))
                .size(11)
                .color(palette.muted),
        ]
        .spacing(8),
    );
    for note in trashed {
        list = list.push(note_card::view(state, note, false));
        list = list.push(
            row![
                label_button(
                    "Restore",
                    None,
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::RestoreNote(note.id.clone()))
                ),
                label_button(
                    "Delete permanently",
                    None,
                    palette,
                    ButtonKind::Danger,
                    Some(Message::OpenDialog(DialogKind::ConfirmDelete {
                        note_id: note.id.clone(),
                        permanent: true,
                    })),
                ),
            ]
            .spacing(6),
        );
    }
    scrollable(list).height(Length::Fill).into()
}
