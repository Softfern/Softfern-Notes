//! A compact note preview used in both list and grid layouts.

use iced::widget::{column, container, mouse_area, row, text};
use iced::{Background, Border, Element, Length};

use super::icon::{self, Icon};
use crate::app::{AppState, Message};
use crate::config::parse_color;
use crate::themes::flat_style;
use crate::utils::{format_modified, truncate};

pub fn view<'a>(
    state: &'a AppState,
    note: &'a crate::models::Note,
    grid: bool,
) -> Element<'a, Message> {
    let palette = state.palette();
    let selected = state.editor.note_id.as_deref() == Some(note.id.as_str());
    let padding = if palette.compact { 8 } else { 10 };
    let dot = container(iced::widget::Space::new().width(10).height(10))
        .style(move |_theme| flat_style(parse_color(&note.color), 5.0))
        .padding(1);
    let mut title_row = row![dot, text(truncate(&note.title, 42)).size(13)].spacing(8);
    if note.pinned {
        title_row = title_row.push(icon::view::<Message>(Icon::Pin, 12, palette.accent));
    }
    if note.archived {
        title_row =
            title_row.push(icon::view::<Message>(Icon::Archive, 12, palette.muted));
    }

    let mut body = column![title_row]
        .spacing(if grid { 7 } else { 3 })
        .width(Length::Fill);

    if grid {
        body = body.push(
            text(truncate(&note.preview(), 90))
                .size(12)
                .color(palette.muted)
                .line_height(1.35),
        );
    } else {
        body = body.push(
            text(note.preview())
                .size(12)
                .color(palette.muted)
                .width(Length::Fill)
                .line_height(1.2),
        );
    }

    let footer = row![
        text(format_modified(note.updated_at))
            .size(11)
            .color(palette.muted),
        iced::widget::Space::new().width(Length::Fill),
    ];
    body = body.push(footer);

    let background = if selected {
        iced::widget::container::Style {
            background: Some(Background::Color(palette.elevated)),
            border: Border {
                color: palette.accent,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..iced::widget::container::Style::default()
        }
    } else {
        iced::widget::container::Style {
            background: Some(Background::Color(palette.surface)),
            border: Border {
                color: palette.border,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..iced::widget::container::Style::default()
        }
    };

    let card = container(body)
        .padding(padding)
        .width(Length::Fill)
        .style(move |_theme| background);

    mouse_area(card)
        .on_press(Message::SelectNote(note.id.clone()))
        .on_right_press(Message::ContextNote(Some(note.id.clone())))
        .into()
}

pub fn color_dot<'a>(note: &'a crate::models::Note) -> Element<'a, Message> {
    container(iced::widget::Space::new().width(18).height(18))
        .style(move |_theme| flat_style(parse_color(&note.color), 9.0))
        .into()
}
