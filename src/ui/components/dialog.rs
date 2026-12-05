//! Modal dialogs. Nothing here is decorative: every dialog changes state.

use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Element, Length};

use super::button::label_button;
use crate::app::{DialogKind, Message};
use crate::themes::{ButtonKind, button_style};

pub fn view(state: &crate::app::AppState) -> Option<Element<'_, Message>> {
    let dialog = state.dialog.as_ref()?;
    let palette = state.palette();
    let (title, body, has_input, confirm_label, destructive) = match &dialog.kind {
        DialogKind::ConfirmDelete { permanent, .. } => (
            if *permanent {
                "Delete permanently?"
            } else {
                "Move to trash?"
            },
            if *permanent {
                "This note will be permanently removed. This cannot be undone."
            } else {
                "The note can be restored from Trash later."
            },
            false,
            if *permanent {
                "Delete permanently"
            } else {
                "Move to trash"
            },
            true,
        ),
        DialogKind::EmptyTrash => (
            "Empty trash?",
            "All notes in Trash will be permanently deleted. This cannot be undone.",
            false,
            "Empty trash",
            true,
        ),
        DialogKind::NewFolder => (
            "New folder",
            "Enter a name for the folder.",
            true,
            "Create",
            false,
        ),
        DialogKind::RenameFolder { .. } => (
            "Rename folder",
            "Enter the new folder name.",
            true,
            "Rename",
            false,
        ),
        DialogKind::NewTag => (
            "New tag",
            "Enter a name for the tag.",
            true,
            "Create",
            false,
        ),
        DialogKind::RenameTag { .. } => (
            "Rename tag",
            "Enter the new tag name.",
            true,
            "Rename",
            false,
        ),
        DialogKind::ManageFolder { .. } => (
            "Manage folder",
            "Rename or recolour this folder. Notes are never deleted.",
            true,
            "Rename",
            false,
        ),
        DialogKind::ManageTag { .. } => (
            "Manage tag",
            "Rename or recolour this tag. Notes are never deleted.",
            true,
            "Rename",
            false,
        ),
        DialogKind::SetRepository => (
            "Repository URL",
            "Set the GitHub repository used for update checks and issue reports. Leave empty to disable.",
            true,
            "Save",
            false,
        ),
        DialogKind::RestoreBackup { .. } => (
            "Restore backup",
            "A recovery backup of the current database is created before restoring.",
            false,
            "Restore",
            true,
        ),
        DialogKind::ResetSettings => (
            "Reset settings?",
            "All preferences return to their defaults. Notes are not affected.",
            false,
            "Reset",
            true,
        ),
        DialogKind::Alert { title, body } => {
            (title.as_str(), body.as_str(), false, "OK", false)
        }
        DialogKind::Shortcut { .. } => (
            "Keyboard shortcut",
            "Press a combination such as Ctrl+Shift+N, then click Save.",
            true,
            "Save",
            false,
        ),
    };

    let mut content = column![
        text(title).size(15),
        text(body).size(12).color(palette.muted)
    ]
    .spacing(8)
    .width(Length::Fixed(400.0))
    .padding(18);

    if has_input {
        let placeholder = match dialog.kind {
            DialogKind::SetRepository => "https://github.com/owner/repository",
            DialogKind::Shortcut { .. } => "Ctrl+Shift+N",
            _ => "Name",
        };
        content = content.push(
            text_input(placeholder, &dialog.value)
                .on_input(Message::DialogValue)
                .padding(8)
                .size(13)
                .style(move |_theme, status| {
                    crate::themes::text_input_style(
                        palette,
                        matches!(
                            status,
                            iced::widget::text_input::Status::Focused { .. }
                        ),
                    )
                }),
        );
    }

    match &dialog.kind {
        DialogKind::ManageFolder { id, .. } => {
            content = content.push(crate::ui::components::toolbar::color_selector(
                palette,
                &dialog.secondary,
                Message::DialogColor,
            ));
            content = content.push(
                row![
                    text("Colour hex").size(11).color(palette.muted).width(90),
                    text_input("#3F7D5A", &dialog.secondary)
                        .on_input(Message::DialogColor)
                        .padding(6)
                        .size(12),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
            content = content.push(label_button(
                "Delete folder",
                None,
                palette,
                ButtonKind::Danger,
                Some(Message::DeleteFolder(id.clone())),
            ));
        }
        DialogKind::ManageTag { id, .. } => {
            content = content.push(crate::ui::components::toolbar::color_selector(
                palette,
                &dialog.secondary,
                Message::DialogColor,
            ));
            content = content.push(
                row![
                    text("Colour hex").size(11).color(palette.muted).width(90),
                    text_input("#3F7D5A", &dialog.secondary)
                        .on_input(Message::DialogColor)
                        .padding(6)
                        .size(12),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
            content = content.push(label_button(
                "Delete tag",
                None,
                palette,
                ButtonKind::Danger,
                Some(Message::DeleteTag(id.clone())),
            ));
        }
        _ => {}
    }

    if let DialogKind::RestoreBackup { file } = &dialog.kind {
        let mut list =
            column![text("Available backups").size(11).color(palette.muted)].spacing(3);
        for info in &state.backups {
            let active = &info.file == file;
            list = list.push(
                button(
                    text(format!("{}  -  {} KB", info.file, info.bytes / 1024)).size(11),
                )
                .padding([4, 6])
                .style(move |_theme, _status| {
                    button_style(
                        palette,
                        if active {
                            ButtonKind::Active
                        } else {
                            ButtonKind::Ghost
                        },
                        iced::widget::button::Status::Active,
                        4.0,
                    )
                })
                .on_press(Message::OpenDialog(
                    DialogKind::RestoreBackup {
                        file: info.file.clone(),
                    },
                )),
            );
        }
        content = content.push(scrollable(list).height(180));
    }

    if let Some(error) = &dialog.error {
        content = content.push(
            row![
                super::icon::view::<Message>(
                    crate::ui::components::icon::Icon::Alert,
                    14,
                    palette.danger
                ),
                text(error).size(12).color(palette.danger),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }

    let actions = row![
        iced::widget::Space::new().width(Length::Fill),
        label_button(
            "Cancel",
            None,
            palette,
            ButtonKind::Secondary,
            Some(Message::DialogCancel)
        ),
        label_button(
            confirm_label,
            None,
            palette,
            if destructive {
                ButtonKind::Danger
            } else {
                ButtonKind::Primary
            },
            Some(Message::DialogConfirm),
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    content = content.push(actions);

    let card = container(content)
        .style(move |_theme| iced::widget::container::Style {
            text_color: None,
            background: Some(iced::Background::Color(palette.surface)),
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: 9.0.into(),
            },
            shadow: iced::Shadow::default(),
            snap: true,
        })
        .max_width(440);

    Some(
        container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(move |_theme| iced::widget::container::Style {
                text_color: None,
                background: Some(iced::Background::Color(iced::Color {
                    a: 0.45,
                    ..palette.background
                })),
                ..iced::widget::container::Style::default()
            })
            .into(),
    )
}
