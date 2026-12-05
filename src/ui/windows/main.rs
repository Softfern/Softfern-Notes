//! Main application window: sidebar, notes list and editor.

use iced::widget::{
    column, container, markdown, row, scrollable, stack, text, text_editor, text_input,
};
use iced::{Alignment, Element, Length};

use crate::app::{Message, Navigation};
use crate::themes::{ButtonKind, pad, text_input_style};
use crate::ui::components::button::icon_button;
use crate::ui::components::dialog;
use crate::ui::components::icon::Icon;
use crate::ui::components::sidebar;
use crate::ui::components::toolbar::{color_selector, formatting};
use crate::ui::pages::{archive, notes, settings, trash};
use crate::utils::format_full;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let sidebar = sidebar::view(state);

    let middle: Element<'_, Message> = match state.navigation {
        Navigation::Settings => settings::view(state),
        Navigation::Archive => archive::view(state),
        Navigation::Trash => trash::view(state),
        _ => notes::view(state),
    };

    let editor = editor_pane(state);
    let content = row![sidebar, middle, editor]
        .height(Length::Fill)
        .width(Length::Fill);

    let mut layers: Vec<Element<'_, Message>> = vec![content.into()];
    if let Some(overlay) = dialog::view(state) {
        layers.push(overlay);
    }
    if let Some(toast) = &state.toast {
        layers.push(toast_view(palette, toast));
    }
    stack(layers).into()
}

fn editor_pane(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let editor = &state.editor;
    let note_id = editor.note_id.clone();

    let title = text_input("Untitled note", &editor.title)
        .font(crate::themes::font(&state.config.appearance.font_family))
        .on_input(Message::TitleEdited)
        .padding(if palette.compact { 6 } else { 8 })
        .size(15)
        .style(move |_theme, status: iced::widget::text_input::Status| {
            text_input_style(
                palette,
                matches!(status, iced::widget::text_input::Status::Focused { .. }),
            )
        });

    let pinned = state
        .note(editor.note_id.as_deref().unwrap_or(""))
        .is_some_and(|note| note.pinned);

    let mut header = row![
        icon_button(
            Icon::SidebarRight,
            "Focus notes list",
            14,
            palette,
            ButtonKind::Ghost,
            None,
        ),
        title,
        icon_button(
            Icon::Pin,
            if pinned { "Unpin note" } else { "Pin note" },
            14,
            palette,
            if pinned {
                ButtonKind::Active
            } else {
                ButtonKind::Ghost
            },
            note_id.as_ref().map(|id| Message::TogglePin(id.clone())),
        ),
        icon_button(
            Icon::Sticky,
            "Open in sticky window",
            14,
            palette,
            ButtonKind::Ghost,
            note_id.as_ref().map(|id| Message::OpenSticky(id.clone())),
        ),
        icon_button(
            Icon::Save,
            "Save now (Ctrl+S)",
            14,
            palette,
            ButtonKind::Ghost,
            Some(Message::SaveNow),
        ),
    ]
    .spacing(5)
    .align_y(Alignment::Center)
    .padding(pad(10, 12, 6, 12));

    if note_id.is_some() {
        header = header.push(icon_button(
            Icon::Copy,
            "Duplicate note",
            14,
            palette,
            ButtonKind::Ghost,
            note_id.as_ref().map(|id| Message::Duplicate(id.clone())),
        ));
        header = header.push(icon_button(
            Icon::Archive,
            "Archive note",
            14,
            palette,
            ButtonKind::Ghost,
            note_id.as_ref().map(|id| Message::ArchiveNote(id.clone())),
        ));
        header = header.push(icon_button(
            Icon::Trash,
            "Move to trash",
            14,
            palette,
            ButtonKind::Danger,
            note_id.as_ref().map(|id| Message::TrashNote(id.clone())),
        ));
    }

    let mut body = column![].spacing(6).width(Length::Fill);
    body = body.push(header);
    body = body.push(container(formatting(palette, editor, None)).padding([0, 12]));
    body = body.push(
        container(color_selector(
            palette,
            &editor.color,
            Message::ColorChanged,
        ))
        .padding(pad(0, 12, 4, 12)),
    );

    if editor.find_visible {
        body = body.push(
            container(
                row![
                    text_input("Find", &editor.find)
                        .on_input(Message::FindChanged)
                        .padding(6)
                        .size(12),
                    text_input("Replace", &editor.replace)
                        .on_input(Message::ReplaceChanged)
                        .padding(6)
                        .size(12),
                    icon_button(
                        Icon::Check,
                        "Replace all",
                        14,
                        palette,
                        ButtonKind::Secondary,
                        Some(Message::ReplaceAll)
                    ),
                    icon_button(
                        Icon::Close,
                        "Close find and replace",
                        14,
                        palette,
                        ButtonKind::Ghost,
                        Some(Message::ToggleFindReplace)
                    ),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([0, 12]),
        );
    }

    let text_area: Element<'_, Message> = if editor.preview {
        scrollable(
            container(
                markdown::view(&state.preview_items, state.iced_theme())
                    .map(Message::LinkClicked),
            )
            .padding([12, 16])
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
            .on_action(Message::ContentEdited)
            .placeholder("Write something...")
            .size(f32::from(state.config.editor.font_size))
            .line_height(iced::Pixels(line_height))
            .wrapping(wrapping)
            .padding([10, 14])
            .height(Length::Fill)
            .style(move |_theme, _status| iced::widget::text_editor::Style {
                background: iced::Background::Color(palette.surface),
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

    body = body.push(container(text_area).height(Length::Fill).padding([0, 8]));

    let counts = {
        let mut parts = Vec::new();
        if state.config.editor.show_word_count {
            parts.push(format!("{} words", editor.words()));
        }
        if state.config.editor.show_char_count {
            parts.push(format!("{} characters", editor.chars()));
        }
        parts.join("  -  ")
    };
    let modified = state
        .note(editor.note_id.as_deref().unwrap_or(""))
        .map(|note| format_full(note.updated_at))
        .unwrap_or_default();

    let footer = row![
        text(counts).size(11).color(palette.muted),
        iced::widget::Space::new().width(Length::Fill),
        text(modified).size(11).color(palette.muted),
        text(state.autosave.status.label()).size(11).color(
            if matches!(
                state.autosave.status,
                crate::services::autosave::SaveStatus::Error(_)
            ) {
                palette.danger
            } else {
                palette.muted
            }
        ),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .padding([6, 14]);
    body = body.push(footer);

    container(body)
        .width(Length::FillPortion(2))
        .height(Length::Fill)
        .style(move |_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(palette.background)),
            ..iced::widget::container::Style::default()
        })
        .into()
}

fn toast_view(palette: crate::themes::AppPalette, message: &str) -> Element<'_, Message> {
    container(
        row![
            icon_button(
                Icon::Close,
                "Dismiss message",
                13,
                palette,
                ButtonKind::Ghost,
                Some(Message::DismissToast),
            ),
            text(message).size(12).color(palette.text),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([8, 12])
    .style(move |_theme| iced::widget::container::Style {
        background: Some(iced::Background::Color(palette.elevated)),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..iced::widget::container::Style::default()
    })
    .width(360)
    .into()
}
