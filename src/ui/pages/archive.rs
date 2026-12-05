//! Archive view.

use iced::widget::{column, container, scrollable, text};
use iced::{Element, Length};

use crate::app::Message;
use crate::themes::{AppPalette, ButtonKind};
use crate::ui::components::button::label_button;
use crate::ui::components::note_card;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let archived: Vec<_> = state
        .notes
        .iter()
        .filter(|note| note.archived && !note.deleted)
        .collect();
    if archived.is_empty() {
        return empty(palette, "Archive is empty");
    }
    let mut list = column![].spacing(4).padding(12);
    for note in archived {
        list = list.push(note_card::view(state, note, false));
        list = list.push(row_of_actions(
            palette,
            "Restore",
            Message::RestoreNote(note.id.clone()),
            "Move to trash",
            Message::TrashNote(note.id.clone()),
        ));
    }
    scrollable(list).height(Length::Fill).into()
}

fn row_of_actions(
    palette: AppPalette,
    primary: &'static str,
    primary_msg: Message,
    secondary: &'static str,
    secondary_msg: Message,
) -> Element<'static, Message> {
    iced::widget::row![
        label_button(
            primary,
            None,
            palette,
            ButtonKind::Secondary,
            Some(primary_msg)
        ),
        label_button(
            secondary,
            None,
            palette,
            ButtonKind::Ghost,
            Some(secondary_msg)
        ),
    ]
    .spacing(6)
    .into()
}

pub fn empty(palette: AppPalette, label: &str) -> Element<'_, Message> {
    container(text(label).size(13).color(palette.muted))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}
