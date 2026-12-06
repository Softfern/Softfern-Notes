//! Main application window: sidebar, notes list, and editor.

use iced::widget::{column, container, markdown, row, scrollable, stack, text_editor};
use iced::{Alignment, Background, Border, Element, Length};
use softfern_core::icons::Icon;
use softfern_core::ui::theme::{Space, TextRole};
use softfern_core::ui::{
    ButtonVariant, NotificationKind, button, icon_button, modal, notification, page,
    text, text_input, toolbar,
};

use crate::app::{Message, Navigation};
use crate::ui::components::dialog;
use crate::ui::components::empty_state::empty_state;
use crate::ui::components::sidebar;
use crate::ui::components::toolbar::{color_selector, formatting};
use crate::ui::pages::{about, archive, notes, settings, trash};
use crate::utils::format_full;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let sidebar = sidebar::view(state);

    let content: Element<'_, Message> = match &state.navigation {
        Navigation::Settings => row![sidebar, settings::view(state)]
            .spacing(theme.space(Space::Sm))
            .height(Length::Fill)
            .width(Length::Fill)
            .into(),
        Navigation::About => row![sidebar, about::view(state)]
            .spacing(theme.space(Space::Sm))
            .height(Length::Fill)
            .width(Length::Fill)
            .into(),
        Navigation::Archive | Navigation::Trash => {
            let middle: Element<'_, Message> = if state.navigation == Navigation::Archive
            {
                archive::view(state)
            } else {
                trash::view(state)
            };
            row![sidebar, middle, editor_pane(state)]
                .spacing(theme.space(Space::Sm))
                .height(Length::Fill)
                .width(Length::Fill)
                .into()
        }
        _ => row![sidebar, notes::view(state), editor_pane(state)]
            .spacing(theme.space(Space::Sm))
            .height(Length::Fill)
            .width(Length::Fill)
            .into(),
    };

    let base: Element<'_, Message> = page(
        &theme,
        container(content)
            .padding(theme.space(Space::Sm))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .into();

    let with_dialog = if let Some(panel) = dialog::view(state) {
        modal(&theme, base, panel)
    } else {
        base
    };

    if let Some(toast) = &state.toast {
        let kind = if toast.contains("error")
            || toast.contains("Error")
            || toast.contains("Could not")
            || toast.contains("failed")
            || toast.contains("unavailable")
        {
            NotificationKind::Danger
        } else {
            NotificationKind::Info
        };
        let toast = container(notification(
            &theme,
            kind,
            "Softfern Notes",
            toast.clone(),
            Some(Message::DismissToast),
        ))
        .width(Length::Fixed(420.0));
        let overlay = container(toast)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(theme.space(Space::Lg))
            .align_x(Alignment::End)
            .align_y(Alignment::End);
        stack![with_dialog, overlay].into()
    } else {
        with_dialog
    }
}

fn editor_pane(state: &crate::app::AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let palette = theme.ui_palette();
    let editor = &state.editor;
    let note_id = editor.note_id.clone();

    let Some(note_id) = note_id else {
        return container(empty_state(
            &theme,
            Icon::Note,
            "Select a note",
            "Choose a note from the list or create a new one to start writing.",
            Some(
                button(&theme, "New note")
                    .icon(Icon::Add)
                    .variant(ButtonVariant::Primary)
                    .on_press(Message::NewNote)
                    .into(),
            ),
        ))
        .width(Length::FillPortion(2))
        .height(Length::Fill)
        .style({
            let page_theme = theme.clone();
            move |_iced_theme| softfern_core::ui::styles::page(&page_theme)
        })
        .into();
    };

    let pinned = state.note(&note_id).is_some_and(|note| note.pinned);

    let title = text_input(&theme, "Untitled note", &editor.title)
        .font(theme.typography.semibold)
        .size(theme.font_size(TextRole::Title))
        .on_input(Message::TitleEdited)
        .width(Length::Fill);

    let actions = row![
        title,
        icon_button(&theme, Icon::Star)
            .tooltip(if pinned { "Unpin note" } else { "Pin note" })
            .variant(if pinned {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .on_press(Message::TogglePin(note_id.clone())),
        icon_button(&theme, Icon::ExternalLink)
            .tooltip("Open in sticky window")
            .on_press(Message::OpenSticky(note_id.clone())),
        icon_button(&theme, Icon::Save)
            .tooltip("Save now (Ctrl+S)")
            .on_press(Message::SaveNow),
        icon_button(&theme, Icon::Copy)
            .tooltip("Duplicate note")
            .on_press(Message::Duplicate(note_id.clone())),
        icon_button(&theme, Icon::Archive)
            .tooltip("Archive note")
            .on_press(Message::ArchiveNote(note_id.clone())),
        icon_button(&theme, Icon::Trash)
            .tooltip("Move to trash")
            .variant(ButtonVariant::Danger)
            .on_press(Message::TrashNote(note_id.clone())),
    ]
    .spacing(theme.space(Space::Xs))
    .align_y(Alignment::Center);

    let header = toolbar(&theme, actions);

    let mut body = column![]
        .spacing(theme.space(Space::Sm))
        .width(Length::Fill);
    body = body.push(header);
    body = body.push(formatting(&theme, editor, None));
    body = body.push(
        container(color_selector(&theme, &editor.color, Message::ColorChanged))
            .padding(iced::Padding::from([0.0, theme.space(Space::Sm)])),
    );

    if editor.find_visible {
        body = body.push(
            row![
                text_input(&theme, "Find", &editor.find)
                    .on_input(Message::FindChanged)
                    .width(Length::Fill),
                text_input(&theme, "Replace", &editor.replace)
                    .on_input(Message::ReplaceChanged)
                    .width(Length::Fill),
                icon_button(&theme, Icon::CheckCircle)
                    .tooltip("Replace all")
                    .variant(ButtonVariant::Secondary)
                    .on_press(Message::ReplaceAll),
                icon_button(&theme, Icon::Close)
                    .tooltip("Close find and replace")
                    .on_press(Message::ToggleFindReplace),
            ]
            .spacing(theme.space(Space::Xs))
            .align_y(Alignment::Center),
        );
    }

    let text_area: Element<'_, Message> = if editor.preview {
        scrollable(
            container(
                markdown::view(&state.preview_items, state.iced_theme())
                    .map(Message::LinkClicked),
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
            .on_action(Message::ContentEdited)
            .placeholder("Write something...")
            .size(f32::from(state.config.editor.font_size))
            .line_height(iced::Pixels(line_height))
            .wrapping(wrapping)
            .padding(theme.space(Space::Md))
            .height(Length::Fill)
            .style(move |_theme, _status| iced::widget::text_editor::Style {
                background: Background::Color(palette.surface),
                border: Border::default(),
                value: palette.text,
                selection: iced::Color {
                    a: 0.25,
                    ..palette.accent
                },
                placeholder: palette.text_muted,
            })
            .into()
    };

    body = body.push(container(text_area).height(Length::Fill));

    let counts = {
        let mut parts = Vec::new();
        if state.config.editor.show_word_count {
            parts.push(format!("{} words", editor.words()));
        }
        if state.config.editor.show_char_count {
            parts.push(format!("{} characters", editor.chars()));
        }
        parts.join("  ·  ")
    };
    let modified = state
        .note(&note_id)
        .map(|note| format_full(note.updated_at))
        .unwrap_or_default();
    let save_status = state.autosave.status.label();
    let save_color = if matches!(
        state.autosave.status,
        crate::services::autosave::SaveStatus::Error(_)
    ) {
        palette.danger
    } else {
        palette.text_muted
    };

    body = body.push(
        row![
            text::caption(&theme, counts),
            iced::widget::Space::new().width(Length::Fill),
            text::caption(&theme, modified),
            text::caption(&theme, save_status).color(save_color),
        ]
        .spacing(theme.space(Space::Md))
        .align_y(Alignment::Center)
        .padding(iced::Padding::from([theme.space(Space::Xs), 0.0])),
    );

    container(body)
        .width(Length::FillPortion(2))
        .height(Length::Fill)
        .padding(theme.space(Space::Md))
        .style({
            let page_theme = theme.clone();
            move |_iced_theme| softfern_core::ui::styles::page(&page_theme)
        })
        .into()
}
