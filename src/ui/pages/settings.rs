//! Settings page. Every control writes straight to `Config` and persists it.

use iced::widget::{
    button, checkbox, column, container, row, scrollable, slider, text, text_input,
};
use iced::{Alignment, Element, Length};

use crate::app::{DialogKind, Message, SettingChange};
use crate::config::ThemeMode;
use crate::shortcuts::Action as ShortcutAction;
use crate::themes::{ButtonKind, button_style, pad, text_input_style};
use crate::ui::components::button::label_button;
use crate::ui::components::icon::Icon;
use crate::ui::components::toolbar::color_selector;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let config = &state.config;

    let mut content = column![]
        .spacing(10)
        .padding(pad(12, 16, 28, 16))
        .width(Length::Fill);

    content = content.push(section("General"));
    content = content.push(card(
        palette,
        column![
            toggle_row(
                "Launch on system startup",
                config.general.launch_on_startup,
                SettingChange::LaunchStartup,
                palette,
            ),
            toggle_row(
                "Minimize to system tray",
                config.general.minimize_to_tray && crate::platform::tray_supported(),
                SettingChange::MinimizeTray,
                palette,
            ),
            toggle_row(
                "Restore open sticky notes",
                config.general.restore_open_notes,
                SettingChange::RestoreNotes,
                palette,
            ),
            toggle_row(
                "Confirm before deleting notes",
                config.general.confirm_delete,
                SettingChange::ConfirmDelete,
                palette,
            ),
            input_row(
                "Default note title",
                &config.general.default_title,
                "Untitled note",
                SettingChange::DefaultTitle,
                palette,
            ),
            slider_row(
                "Autosave delay",
                config.general.autosave_ms as u16,
                200..=5000,
                100,
                |value| SettingChange::Autosave(u64::from(value)),
                |value| format!("{} ms", value * 100),
                palette,
            ),
            input_row(
                "Language",
                &config.general.language,
                "System",
                SettingChange::Language,
                palette,
            ),
        ]
        .spacing(6),
    ));

    content = content.push(section("Appearance"));
    let next_theme = match config.appearance.theme {
        ThemeMode::Light => ThemeMode::Dark,
        ThemeMode::Dark => ThemeMode::System,
        ThemeMode::System => ThemeMode::Light,
    };
    content = content.push(card(
        palette,
        column![
            choice_row(
                "Theme",
                config.appearance.theme.label(),
                Icon::Palette,
                Message::Setting(SettingChange::Theme(next_theme)),
                palette,
            ),
            color_selector(palette, &config.appearance.accent, |color| {
                Message::Setting(SettingChange::Accent(color))
            }),
            input_row(
                "Accent hex colour",
                &config.appearance.accent,
                "#3F7D5A",
                SettingChange::Accent,
                palette,
            ),
            input_row(
                "Interface font",
                &config.appearance.font_family,
                "SansSerif",
                SettingChange::FontFamily,
                palette,
            ),
            slider_row(
                "Interface font size",
                config.appearance.font_size,
                10..=28,
                1,
                SettingChange::FontSize,
                |value| format!("{value} px"),
                palette,
            ),
            slider_row(
                "Interface scaling",
                (config.appearance.ui_scale * 100.0) as u16,
                75..=200,
                5,
                |value| SettingChange::Scale(f32::from(value) / 100.0),
                |value| format!("{value}%"),
                palette,
            ),
            slider_row(
                "Window opacity",
                (config.appearance.window_opacity * 100.0) as u16,
                35..=100,
                5,
                |value| SettingChange::WindowOpacity(f32::from(value) / 100.0),
                |value| format!("{value}%"),
                palette,
            ),
            toggle_row(
                "Compact interface",
                config.appearance.compact,
                SettingChange::Compact,
                palette
            ),
            toggle_row(
                "Animations",
                config.appearance.animations,
                SettingChange::Animations,
                palette
            ),
            color_selector(palette, &config.general.default_color, |color| {
                Message::Setting(SettingChange::DefaultColor(color))
            }),
            input_row(
                "Default note colour",
                &config.general.default_color,
                "#F1F5EC",
                SettingChange::DefaultColor,
                palette,
            ),
        ]
        .spacing(6),
    ));

    content = content.push(section("Editor"));
    content = content.push(card(
        palette,
        column![
            toggle_row(
                "Word wrapping",
                config.editor.word_wrap,
                SettingChange::WordWrap,
                palette
            ),
            toggle_row(
                "Show word count",
                config.editor.show_word_count,
                SettingChange::ShowWords,
                palette
            ),
            toggle_row(
                "Show character count",
                config.editor.show_char_count,
                SettingChange::ShowChars,
                palette
            ),
            toggle_row(
                "Markdown preview available",
                config.editor.markdown_preview,
                SettingChange::MarkdownPreview,
                palette
            ),
            input_row(
                "Editor font",
                &config.editor.font_family,
                "SansSerif",
                SettingChange::EditorFont,
                palette,
            ),
            slider_row(
                "Editor font size",
                config.editor.font_size,
                9..=32,
                1,
                SettingChange::EditorFontSize,
                |value| format!("{value} px"),
                palette,
            ),
            slider_row(
                "Line spacing",
                (config.editor.line_spacing * 100.0) as u16,
                100..=250,
                5,
                |value| SettingChange::LineSpacing(f32::from(value) / 100.0),
                |value| format!("{:.2}", f32::from(value) / 100.0),
                palette,
            ),
        ]
        .spacing(6),
    ));

    content = content.push(section("Keyboard shortcuts"));
    let mut shortcuts = column![].spacing(2);
    for action in ShortcutAction::all() {
        let combo = crate::shortcuts::combo_for(&config.shortcuts, *action);
        let id = action.id().to_owned();
        shortcuts = shortcuts.push(
            row![
                text(action.label()).size(12).color(palette.text).width(200),
                iced::widget::Space::new().width(Length::Fill),
                button(text(combo).size(11))
                    .padding([4, 8])
                    .style(move |_theme, status| {
                        button_style(palette, ButtonKind::Secondary, status, 5.0)
                    })
                    .on_press(Message::OpenDialog(DialogKind::Shortcut {
                        action: id.clone(),
                    })),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }
    content = content.push(card(palette, shortcuts));

    content = content.push(section("Data and privacy"));
    content = content.push(card(
        palette,
        column![
            toggle_row(
                "Automatic backups",
                config.data.automatic_backups,
                SettingChange::AutoBackups,
                palette,
            ),
            slider_row(
                "Backup interval",
                config.data.backup_interval_hours as u16,
                1..=168,
                1,
                |value| SettingChange::BackupInterval(u64::from(value)),
                |value| format!("{value} h"),
                palette,
            ),
            input_row(
                "Backup location",
                config.data.backup_location.as_deref().unwrap_or(""),
                "Use application data folder",
                SettingChange::BackupLocation,
                palette,
            ),
            row![
                label_button(
                    "Import notes",
                    Some(Icon::Import),
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::ImportFiles)
                ),
                label_button(
                    "Export all",
                    Some(Icon::Export),
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::ExportAll)
                ),
                label_button(
                    "Create backup",
                    Some(Icon::Save),
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::BackupNow)
                ),
                label_button(
                    "Restore backup",
                    Some(Icon::ArchiveRestore),
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::RestoreBackupDialog)
                ),
            ]
            .spacing(6)
            .wrap(),
            row![
                label_button(
                    "Open data folder",
                    Some(Icon::FolderOpen),
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::OpenDataFolder)
                ),
                label_button(
                    "Empty trash",
                    Some(Icon::Trash),
                    palette,
                    ButtonKind::Danger,
                    Some(Message::EmptyTrash)
                ),
                label_button(
                    "Reset settings",
                    Some(Icon::Refresh),
                    palette,
                    ButtonKind::Danger,
                    Some(Message::OpenDialog(crate::app::DialogKind::ResetSettings))
                ),
            ]
            .spacing(6)
            .wrap(),
            text("All notes stay on this device. No telemetry, accounts or network requests.")
                .size(11)
                .color(palette.muted),
        ]
        .spacing(8),
    ));

    content = content.push(section("About"));
    content = content.push(card(
        palette,
        column![
            row![
                crate::ui::components::icon::view::<Message>(
                    Icon::Note,
                    28,
                    palette.accent
                ),
                column![
                    text("Softfern Notes").size(15),
                    text("Simple software for everyone.")
                        .size(11)
                        .color(palette.muted),
                ]
                .spacing(2),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            text(format!("Version {}", crate::APP_VERSION)).size(12),
            text(format!("Organization: {}", crate::APP_ORGANIZATION))
                .size(12)
                .color(palette.muted),
            row![
                text("GitHub repository")
                    .size(12)
                    .color(palette.text)
                    .width(150),
                text(if config.repository_url.is_empty() {
                    "Not configured"
                } else {
                    &config.repository_url
                })
                .size(11)
                .color(palette.muted),
                iced::widget::Space::new().width(Length::Fill),
                label_button(
                    "Set",
                    None,
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::OpenDialog(crate::app::DialogKind::SetRepository))
                ),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                label_button(
                    "Check for updates",
                    Some(Icon::Refresh),
                    palette,
                    ButtonKind::Secondary,
                    Some(Message::CheckUpdates)
                ),
                label_button(
                    "Report an issue",
                    Some(Icon::Github),
                    palette,
                    ButtonKind::Secondary,
                    report_issue(state)
                ),
            ]
            .spacing(6),
            text(state.update_status.as_deref().unwrap_or(""))
                .size(11)
                .color(palette.muted),
            text("MIT License | Hugeicons (MIT) | Iced (MIT) | SQLite (public domain)")
                .size(11)
                .color(palette.muted),
        ]
        .spacing(8),
    ));

    scrollable(content).height(Length::Fill).into()
}

fn report_issue(state: &crate::app::AppState) -> Option<Message> {
    crate::config::repository_url(&state.config)
        .map(|url| Message::LinkClicked(format!("{url}/issues/new")))
}

fn section(title: &str) -> Element<'_, Message> {
    text(title).size(12).into()
}

fn card<'a>(
    palette: crate::themes::AppPalette,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    container(content)
        .padding(if palette.compact { 10 } else { 14 })
        .width(Length::Fill)
        .style(move |_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(palette.surface)),
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..iced::widget::container::Style::default()
        })
        .into()
}

fn toggle_row(
    label: &'static str,
    value: bool,
    change: fn(bool) -> SettingChange,
    palette: crate::themes::AppPalette,
) -> Element<'static, Message> {
    row![
        text(label).size(12).color(palette.text),
        iced::widget::Space::new().width(Length::Fill),
        checkbox(value).on_toggle(move |value| Message::Setting(change(value))),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn input_row<'a>(
    label: &'static str,
    value: &'a str,
    placeholder: &'a str,
    change: impl Fn(String) -> SettingChange + 'static,
    palette: crate::themes::AppPalette,
) -> Element<'a, Message> {
    row![
        text(label).size(12).color(palette.text).width(150),
        text_input(placeholder, value)
            .on_input(move |value| Message::Setting(change(value)))
            .padding(6)
            .size(12)
            .style(move |_theme, status| text_input_style(
                palette,
                matches!(status, iced::widget::text_input::Status::Focused { .. }),
            )),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn slider_row(
    label: &'static str,
    value: u16,
    range: std::ops::RangeInclusive<u16>,
    step: u16,
    change: fn(u16) -> SettingChange,
    display: fn(u16) -> String,
    palette: crate::themes::AppPalette,
) -> Element<'static, Message> {
    row![
        text(label).size(12).color(palette.text).width(150),
        slider(range, value, move |value| Message::Setting(change(value)))
            .step(step)
            .width(180),
        text(display(value)).size(11).color(palette.muted),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn choice_row(
    label: &'static str,
    value: &'static str,
    glyph: Icon,
    message: Message,
    palette: crate::themes::AppPalette,
) -> Element<'static, Message> {
    row![
        text(label).size(12).color(palette.text).width(150),
        button(
            row![
                crate::ui::components::icon::view::<Message>(glyph, 13, palette.muted),
                text(value).size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([5, 8])
        .style(move |_theme, status| button_style(
            palette,
            ButtonKind::Secondary,
            status,
            6.0
        ))
        .on_press(message),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}
