//! Compact formatting toolbar shared by the main editor and sticky windows.

use iced::widget::{container, row, text};
use iced::{Element, Length};

use super::button::icon_button;
use super::icon::Icon;
use crate::app::{FormatAction, Message};
use crate::config::parse_color;
use crate::themes::{AppPalette, ButtonKind, flat_style};

const NOTE_COLORS: &[&str] = &[
    "#F1F5EC", "#FDF3D8", "#FCE4DE", "#E4EEF8", "#EFE5F5", "#F4F4F4",
];

pub fn formatting<'a>(
    palette: AppPalette,
    editor: &crate::app::EditorState,
    sticky_id: Option<&'a str>,
) -> Element<'a, Message> {
    let wrap = |action: FormatAction| -> Message {
        match sticky_id {
            Some(id) => Message::StickyFormat(id.to_owned(), action),
            None => match action {
                FormatAction::Undo => Message::Undo,
                FormatAction::Redo => Message::Redo,
                FormatAction::Bold => Message::Bold,
                FormatAction::Italic => Message::Italic,
                FormatAction::Checklist => Message::Checklist,
                FormatAction::SelectAll => Message::SelectAllMain,
            },
        }
    };

    let mut tools = row![].spacing(2).align_y(iced::Alignment::Center);

    tools = tools
        .push(icon_button(
            Icon::Undo,
            "Undo (Ctrl+Z)",
            14,
            palette,
            ButtonKind::Ghost,
            Some(wrap(FormatAction::Undo)),
        ))
        .push(icon_button(
            Icon::Redo,
            "Redo (Ctrl+Y)",
            14,
            palette,
            ButtonKind::Ghost,
            Some(wrap(FormatAction::Redo)),
        ))
        .push(separator(palette))
        .push(icon_button(
            Icon::Bold,
            "Bold (Ctrl+B)",
            14,
            palette,
            ButtonKind::Ghost,
            Some(wrap(FormatAction::Bold)),
        ))
        .push(icon_button(
            Icon::Italic,
            "Italic (Ctrl+I)",
            14,
            palette,
            ButtonKind::Ghost,
            Some(wrap(FormatAction::Italic)),
        ))
        .push(icon_button(
            Icon::Checklist,
            "Checklist",
            14,
            palette,
            ButtonKind::Ghost,
            Some(wrap(FormatAction::Checklist)),
        ))
        .push(separator(palette))
        .push(icon_button(
            Icon::Search,
            "Find and replace (Ctrl+H)",
            14,
            palette,
            ButtonKind::Ghost,
            Some(Message::ToggleFindReplace),
        ))
        .push(icon_button(
            if editor.preview {
                Icon::HidePreview
            } else {
                Icon::Preview
            },
            "Toggle Markdown preview",
            14,
            palette,
            if editor.preview {
                ButtonKind::Active
            } else {
                ButtonKind::Ghost
            },
            Some(match sticky_id {
                Some(id) => Message::StickyPreview(id.to_owned()),
                None => Message::TogglePreview,
            }),
        ));

    container(tools)
        .padding([4, 6])
        .width(Length::Fill)
        .style(move |_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(palette.elevated)),
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: 6.0.into(),
            },
            ..iced::widget::container::Style::default()
        })
        .into()
}

fn separator(palette: AppPalette) -> Element<'static, Message> {
    container(iced::widget::Space::new().width(1).height(16))
        .style(move |_theme| flat_style(palette.border, 1.0))
        .into()
}

/// Six understated note colours. The active swatch is marked with a check.
pub fn color_selector<'a>(
    palette: AppPalette,
    current: &str,
    on_pick: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let mut row = row![text("Color").size(11).color(palette.muted)]
        .spacing(4)
        .align_y(iced::Alignment::Center);
    for color in NOTE_COLORS {
        let active = current.eq_ignore_ascii_case(color);
        let check: Element<'_, Message> = if active {
            iced::widget::text("+")
                .size(10)
                .color(iced::Color::WHITE)
                .into()
        } else {
            iced::widget::Space::new().width(16).height(16).into()
        };
        let swatch = iced::widget::button(
            container(check)
                .width(18)
                .height(18)
                .center_x(Length::Fixed(18.0))
                .center_y(Length::Fixed(18.0))
                .style(move |_theme| flat_style(parse_color(color), 9.0)),
        )
        .padding(0)
        .style(move |_theme, _status| iced::widget::button::Style {
            background: None,
            text_color: iced::Color::WHITE,
            border: iced::Border {
                color: if active {
                    palette.accent
                } else {
                    palette.border
                },
                width: 1.0,
                radius: 9.0.into(),
            },
            shadow: iced::Shadow::default(),
            snap: true,
        })
        .on_press(on_pick((*color).to_owned()));
        row = row.push(swatch);
    }
    row.into()
}
