//! Modal dialogs built from Softfern UI panels, inputs, and buttons.

use iced::widget::{column, row, scrollable};
use iced::{Alignment, Element, Length};
use softfern_core::ui::theme::{ControlSize, Space};
use softfern_core::ui::{
    ButtonVariant, button, dialog as softfern_dialog, error_message, text, text_input,
};

use crate::app::{DialogKind, Message};
use crate::ui::components::toolbar::color_selector;

pub fn view(state: &crate::app::AppState) -> Option<Element<'_, Message>> {
    let dialog = state.dialog.as_ref()?;
    let theme = state.theme();
    let palette = theme.ui_palette();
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

    let mut content = column![text::body(&theme, body).color(palette.text_secondary),]
        .spacing(theme.space(Space::Md))
        .width(Length::Fill);

    if has_input {
        let placeholder = match dialog.kind {
            DialogKind::SetRepository => "https://github.com/owner/repository",
            DialogKind::Shortcut { .. } => "Ctrl+Shift+N",
            _ => "Name",
        };
        content = content.push(
            text_input(&theme, placeholder, &dialog.value)
                .on_input(Message::DialogValue)
                .width(Length::Fill),
        );
    }

    match &dialog.kind {
        DialogKind::ManageFolder { id, .. } => {
            content = content.push(color_selector(
                &theme,
                &dialog.secondary,
                Message::DialogColor,
            ));
            content = content.push(
                row![
                    text::caption(&theme, "Hex colour"),
                    text_input(&theme, "#2F7044", &dialog.secondary)
                        .on_input(Message::DialogColor)
                        .width(Length::Fill),
                ]
                .spacing(theme.space(Space::Sm))
                .align_y(Alignment::Center),
            );
            content = content.push(
                button(&theme, "Delete folder")
                    .icon(softfern_core::icons::Icon::Trash)
                    .variant(ButtonVariant::Danger)
                    .on_press(Message::DeleteFolder(id.clone())),
            );
        }
        DialogKind::ManageTag { id, .. } => {
            content = content.push(color_selector(
                &theme,
                &dialog.secondary,
                Message::DialogColor,
            ));
            content = content.push(
                row![
                    text::caption(&theme, "Hex colour"),
                    text_input(&theme, "#2F7044", &dialog.secondary)
                        .on_input(Message::DialogColor)
                        .width(Length::Fill),
                ]
                .spacing(theme.space(Space::Sm))
                .align_y(Alignment::Center),
            );
            content = content.push(
                button(&theme, "Delete tag")
                    .icon(softfern_core::icons::Icon::Trash)
                    .variant(ButtonVariant::Danger)
                    .on_press(Message::DeleteTag(id.clone())),
            );
        }
        _ => {}
    }

    if let DialogKind::RestoreBackup { file } = &dialog.kind {
        let mut list = column![text::caption(&theme, "Available backups")]
            .spacing(theme.space(Space::Xs));
        for info in &state.backups {
            let active = &info.file == file;
            list = list.push(
                button(
                    &theme,
                    format!("{}  ·  {} KB", info.file, info.bytes / 1024),
                )
                .variant(if active {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ControlSize::Small)
                .width(Length::Fill)
                .on_press(Message::OpenDialog(
                    DialogKind::RestoreBackup {
                        file: info.file.clone(),
                    },
                )),
            );
        }
        content = content.push(scrollable(list).height(180.0));
    }

    if let Some(error) = &dialog.error {
        content = content.push(error_message(
            &theme,
            "Could not complete this action",
            error.clone(),
            None,
        ));
    }

    content = content.push(
        row![
            iced::widget::Space::new().width(Length::Fill),
            button(&theme, "Cancel")
                .variant(ButtonVariant::Secondary)
                .on_press(Message::DialogCancel),
            button(&theme, confirm_label)
                .variant(if destructive {
                    ButtonVariant::Danger
                } else {
                    ButtonVariant::Primary
                })
                .on_press(Message::DialogConfirm),
        ]
        .spacing(theme.space(Space::Sm))
        .align_y(Alignment::Center),
    );

    Some(softfern_dialog(
        &theme,
        title.to_owned(),
        content,
        Some(Message::DialogCancel),
    ))
}
