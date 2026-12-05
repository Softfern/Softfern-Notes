//! A detached sticky note window.

use iced::widget::{column, container, row, scrollable, text, text_editor, text_input};
use iced::{Alignment, Element, Length, Point, Size, window};

use crate::app::{Message, StickyState};
use crate::database::repository::WindowState;
use crate::models::Note;
use crate::themes::{ButtonKind, text_input_style};
use crate::ui::components::button::icon_button;
use crate::ui::components::icon::Icon;
use crate::ui::components::toolbar::{color_selector, formatting};

/// Builds native window settings, restoring saved geometry when available.
pub fn settings(
    config: &crate::config::Config,
    note: &Note,
    saved: Option<&WindowState>,
) -> window::Settings {
    let position = saved
        .and_then(|state| state.x.zip(state.y))
        .or_else(|| note.x.zip(note.y))
        .map(|(x, y)| window::Position::Specific(Point::new(x, y)))
        .unwrap_or(window::Position::Default);
    let level = if note.always_on_top || saved.is_some_and(|state| state.always_on_top) {
        window::Level::AlwaysOnTop
    } else {
        window::Level::Normal
    };
    window::Settings {
        size: Size::new(
            saved
                .and_then(|state| state.width)
                .or(note.width)
                .unwrap_or(320.0),
            saved
                .and_then(|state| state.height)
                .or(note.height)
                .unwrap_or(260.0),
        ),
        position,
        level,
        min_size: Some(Size::new(240.0, 180.0)),
        exit_on_close_request: false,
        transparent: config.appearance.window_opacity < 1.0
            && crate::platform::opacity_supported(),
        icon: window_icon(),
        ..window::Settings::default()
    }
}

fn window_icon() -> Option<window::Icon> {
    let rgba = crate::platform::app_icon(32);
    window::icon::from_rgba(rgba, 32, 32).ok()
}

pub fn view<'a>(
    state: &'a crate::app::AppState,
    sticky: &'a StickyState,
) -> Element<'a, Message> {
    let palette = state.palette();
    let id = sticky.note_id.as_str();
    let editor = &sticky.editor;
    let note_color = crate::config::parse_color(&editor.color);

    let title = text_input("Untitled note", &editor.title)
        .font(crate::themes::font(&state.config.appearance.font_family))
        .on_input(move |value| Message::StickyTitle(id.to_owned(), value))
        .padding(6)
        .size(13)
        .style(move |_theme, status: iced::widget::text_input::Status| {
            text_input_style(
                palette,
                matches!(status, iced::widget::text_input::Status::Focused { .. }),
            )
        });

    let header = row![
        container(iced::widget::Space::new().width(8).height(8))
            .style(move |_theme| crate::themes::flat_style(note_color, 4.0)),
        title,
        icon_button(
            Icon::OnTop,
            if sticky.always_on_top {
                "Disable always-on-top"
            } else {
                "Enable always-on-top (Ctrl+Shift+P)"
            },
            14,
            palette,
            if sticky.always_on_top {
                ButtonKind::Active
            } else {
                ButtonKind::Ghost
            },
            Some(Message::StickyOnTop(id.to_owned())),
        ),
        icon_button(
            Icon::Save,
            "Save now",
            14,
            palette,
            ButtonKind::Ghost,
            Some(Message::StickySave(id.to_owned())),
        ),
        icon_button(
            Icon::Close,
            "Close window (note is kept)",
            14,
            palette,
            ButtonKind::Ghost,
            Some(Message::StickyClose(id.to_owned())),
        ),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .padding(8);

    let body: Element<'_, Message> = if editor.preview {
        scrollable(
            container(text(editor.text()).size(f32::from(state.config.editor.font_size)))
                .padding(8)
                .width(Length::Fill),
        )
        .height(Length::Fill)
        .into()
    } else {
        let wrapping = if state.config.editor.word_wrap {
            iced_core::text::Wrapping::Word
        } else {
            iced_core::text::Wrapping::None
        };
        text_editor(&editor.content)
            .font(crate::themes::font(&state.config.editor.font_family))
            .on_action(move |action| Message::StickyContent(id.to_owned(), action))
            .placeholder("Write something...")
            .size(f32::from(state.config.editor.font_size))
            .wrapping(wrapping)
            .padding(8)
            .height(Length::Fill)
            .style(move |_theme, _status| iced::widget::text_editor::Style {
                background: iced::Background::Color(note_color),
                border: iced::Border::default(),
                value: palette.text,
                selection: iced::Color {
                    a: 0.25,
                    ..palette.accent
                },
                placeholder: palette.muted,
            })
            .into()
    };

    let footer = row![
        text(format!("{} words", editor.words()))
            .size(10)
            .color(palette.muted),
        iced::widget::Space::new().width(Length::Fill),
    ]
    .padding([2, 8]);

    container(
        column![
            header,
            container(formatting(palette, editor, Some(id))).padding([0, 8]),
            container(color_selector(palette, &editor.color, move |color| {
                Message::StickyColor(id.to_owned(), color)
            }))
            .padding([4, 8]),
            container(body).height(Length::Fill).padding(2),
            footer,
        ]
        .spacing(2)
        .height(Length::Fill),
    )
    .height(Length::Fill)
    .width(Length::Fill)
    .style(move |_theme| iced::widget::container::Style {
        background: Some(iced::Background::Color(palette.surface)),
        ..iced::widget::container::Style::default()
    })
    .into()
}
