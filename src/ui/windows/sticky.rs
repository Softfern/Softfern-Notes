//! A detached sticky note window built from Softfern UI controls.

use iced::widget::{column, container, row, scrollable, text as iced_text, text_editor};
use iced::{Alignment, Background, Border, Color, Element, Length, Point, Size, window};
use softfern_core::icons::Icon;
use softfern_core::ui::theme::{ControlSize, RadiusToken, Space, mix, readable_text};
use softfern_core::ui::{ButtonVariant, icon_button, page, text, text_input, toolbar};

use crate::app::{Message, StickyState};
use crate::database::repository::WindowState;
use crate::models::Note;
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
    let theme = state.theme();
    let palette = theme.ui_palette();
    let id = sticky.note_id.as_str();
    let editor = &sticky.editor;
    let note_color = crate::config::parse_color(&editor.color);
    let note_text = readable_text(note_color);
    let note_background = Color {
        a: if crate::platform::opacity_supported() {
            sticky.opacity.clamp(0.35, 1.0)
        } else {
            1.0
        },
        ..note_color
    };

    let title = text_input(&theme, "Untitled note", &editor.title)
        .font(theme.typography.semibold)
        .on_input(move |value| Message::StickyTitle(id.to_owned(), value))
        .width(Length::Fill);

    let swatch = container(iced::widget::Space::new().width(10).height(10)).style({
        let accent = note_color;
        move |_iced_theme| iced::widget::container::Style {
            background: Some(Background::Color(accent)),
            border: Border {
                color: palette.border_strong,
                width: 1.0,
                radius: 4.0.into(),
            },
            ..iced::widget::container::Style::default()
        }
    });

    let header = toolbar(
        &theme,
        row![
            swatch,
            title,
            icon_button(&theme, Icon::ArrowUp)
                .tooltip(if sticky.always_on_top {
                    "Disable always-on-top"
                } else {
                    "Enable always-on-top"
                })
                .size(ControlSize::Small)
                .variant(if sticky.always_on_top {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_press(Message::StickyOnTop(id.to_owned())),
            icon_button(&theme, Icon::Save)
                .tooltip("Save now")
                .size(ControlSize::Small)
                .on_press(Message::StickySave(id.to_owned())),
            icon_button(&theme, Icon::Close)
                .tooltip("Close window (note is kept)")
                .size(ControlSize::Small)
                .on_press(Message::StickyClose(id.to_owned())),
        ]
        .spacing(theme.space(Space::Xs))
        .align_y(Alignment::Center),
    );

    let body: Element<'_, Message> = if editor.preview {
        scrollable(
            container(
                iced_text(editor.text())
                    .size(f32::from(state.config.editor.font_size))
                    .font(crate::themes::font(&state.config.editor.font_family))
                    .color(note_text),
            )
            .padding(theme.space(Space::Md))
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
        let line_height =
            state.config.editor.line_spacing * f32::from(state.config.editor.font_size);
        text_editor(&editor.content)
            .font(crate::themes::font(&state.config.editor.font_family))
            .on_action(move |action| Message::StickyContent(id.to_owned(), action))
            .placeholder("Write something...")
            .size(f32::from(state.config.editor.font_size))
            .line_height(iced::Pixels(line_height))
            .wrapping(wrapping)
            .padding(theme.space(Space::Md))
            .height(Length::Fill)
            .style(move |_theme, _status| iced::widget::text_editor::Style {
                background: Background::Color(note_background),
                border: Border::default(),
                value: note_text,
                selection: Color {
                    a: 0.25,
                    ..palette.accent
                },
                placeholder: mix(note_text, note_color, 0.45),
            })
            .into()
    };

    let body_theme = theme.clone();
    let body_panel = container(body)
        .height(Length::Fill)
        .width(Length::Fill)
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(Background::Color(note_background)),
            border: Border {
                color: palette.border,
                width: 1.0,
                radius: body_theme.radius(RadiusToken::Md).into(),
            },
            ..iced::widget::container::Style::default()
        });

    let footer = row![
        text::caption(&theme, format!("{} words", editor.words())),
        iced::widget::Space::new().width(Length::Fill),
        text::caption(&theme, "Ctrl+S to save"),
    ]
    .spacing(theme.space(Space::Sm))
    .align_y(Alignment::Center)
    .padding(iced::Padding::from([0.0, theme.space(Space::Sm)]));

    let content = column![
        header,
        formatting(&theme, editor, Some(id)),
        container(color_selector(&theme, &editor.color, move |color| {
            Message::StickyColor(id.to_owned(), color)
        }))
        .padding(iced::Padding::from([0.0, theme.space(Space::Xs)])),
        body_panel,
        footer,
    ]
    .spacing(theme.space(Space::Xs))
    .height(Length::Fill)
    .width(Length::Fill);

    page(
        &theme,
        container(content)
            .padding(theme.space(Space::Sm))
            .height(Length::Fill)
            .width(Length::Fill),
    )
    .into()
}
