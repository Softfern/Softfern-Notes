//! Archive view.

use iced::widget::{column, container, scrollable};
use iced::{Element, Length};
use softfern_core::icons::Icon;
use softfern_core::ui::theme::{ControlSize, Space};
use softfern_core::ui::{ButtonVariant, button, text};

use crate::app::Message;
use crate::ui::components::empty_state::empty_state;
use crate::ui::components::note_card;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let archived: Vec<_> = state
        .notes
        .iter()
        .filter(|note| note.archived && !note.deleted)
        .collect();

    let header = column![
        text::title(&theme, "Archive"),
        text::caption(&theme, format!("{} archived notes", archived.len())),
    ]
    .spacing(theme.space(Space::Xs));

    let content: Element<'_, Message> = if archived.is_empty() {
        empty_state(
            &theme,
            Icon::Archive,
            "Archive is empty",
            "Archived notes stay out of the way and can be restored at any time.",
            None,
        )
    } else {
        let mut list = column![]
            .spacing(theme.space(Space::Sm))
            .width(Length::Fill);
        for note in archived {
            list = list.push(note_card::view(state, note, false));
            list = list.push(
                iced::widget::row![
                    button(&theme, "Restore")
                        .icon(Icon::History)
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Small)
                        .on_press(Message::RestoreNote(note.id.clone())),
                    button(&theme, "Move to trash")
                        .icon(Icon::Trash)
                        .variant(ButtonVariant::Danger)
                        .size(ControlSize::Small)
                        .on_press(Message::TrashNote(note.id.clone())),
                ]
                .spacing(theme.space(Space::Sm))
                .align_y(iced::Alignment::Center),
            );
        }
        scrollable(list)
            .height(Length::Fill)
            .width(Length::Fill)
            .into()
    };

    let panel_theme = theme.clone();
    container(
        column![header, content]
            .spacing(theme.space(Space::Md))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(f32::from(state.list_width))
    .height(Length::Fill)
    .padding(theme.space(Space::Md))
    .style(move |_iced_theme| softfern_core::ui::styles::panel(&panel_theme))
    .into()
}
