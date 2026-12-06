//! A compact note preview used in both list and grid layouts.

use iced::widget::{button as iced_button, column, container, mouse_area, row};
use iced::{Background, Border, Element, Length, Shadow};
use softfern_core::icons::Icon;
use softfern_core::ui::text;
use softfern_core::ui::theme::{RadiusToken, Space, Theme};

use crate::app::{AppState, Message};
use crate::config::parse_color;
use crate::utils::{format_modified, truncate};

pub fn view<'a>(
    state: &'a AppState,
    note: &'a crate::models::Note,
    grid: bool,
) -> Element<'a, Message> {
    let theme = state.theme();
    let selected = state.editor.note_id.as_deref() == Some(note.id.as_str());
    let dot = container(iced::widget::Space::new().width(10).height(10))
        .style({
            let color = parse_color(&note.color);
            move |_iced_theme| iced::widget::container::Style {
                background: Some(Background::Color(color)),
                border: Border {
                    radius: 5.0.into(),
                    ..Border::default()
                },
                ..iced::widget::container::Style::default()
            }
        })
        .padding(1);

    let mut title_row = row![
        dot,
        text::body(&theme, truncate(&note.title, 42)).font(theme.typography.medium)
    ]
    .spacing(theme.space(Space::Sm))
    .align_y(iced::Alignment::Center);

    if note.pinned {
        title_row =
            title_row.push(Icon::Star.view::<Message>(12.0, theme.ui_palette().accent));
    }
    if note.archived {
        title_row = title_row
            .push(Icon::Archive.view::<Message>(12.0, theme.ui_palette().text_muted));
    }

    let mut body = column![title_row]
        .spacing(if grid {
            theme.space(Space::Sm)
        } else {
            theme.space(Space::Xs)
        })
        .width(Length::Fill);

    if grid {
        body = body
            .push(text::caption(&theme, truncate(&note.preview(), 90)).line_height(1.35));
    } else {
        body = body.push(
            text::caption(&theme, note.preview())
                .width(Length::Fill)
                .line_height(1.2),
        );
    }

    body = body.push(
        row![
            text::caption(&theme, format_modified(note.updated_at)),
            iced::widget::Space::new().width(Length::Fill),
        ]
        .spacing(theme.space(Space::Xs)),
    );

    let style_theme = theme.clone();
    let control = iced_button(body)
        .padding(theme.space(Space::Sm))
        .width(Length::Fill)
        .style(move |_iced_theme, status| {
            let palette = style_theme.ui_palette();
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered
                    | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: Some(Background::Color(if selected {
                    palette.accent_subtle
                } else if hovered {
                    palette.surface_hover
                } else {
                    palette.surface
                })),
                text_color: palette.text,
                border: Border {
                    color: if selected {
                        palette.accent
                    } else if hovered {
                        palette.border_strong
                    } else {
                        palette.border
                    },
                    width: 1.0,
                    radius: style_theme.radius(RadiusToken::Md).into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .on_press(Message::SelectNote(note.id.clone()));

    mouse_area(control)
        .on_right_press(Message::ContextNote(Some(note.id.clone())))
        .into()
}

pub fn color_dot<'a>(theme: &Theme, note: &crate::models::Note) -> Element<'a, Message> {
    let color = parse_color(&note.color);
    let radius = theme.radius(RadiusToken::Pill);
    container(iced::widget::Space::new().width(18).height(18))
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: radius.into(),
                ..Border::default()
            },
            ..iced::widget::container::Style::default()
        })
        .into()
}
