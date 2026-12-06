//! Settings page built from Softfern UI settings components.

use iced::widget::{column, row, slider};
use iced::{Alignment, Element, Length};
use softfern_core::icons::Icon;
use softfern_core::ui::theme::{ControlSize, Space};
use softfern_core::ui::{
    ButtonVariant, button, dropdown, setting_row, settings_page, settings_section,
    switch, text, text_input,
};

use crate::app::{DialogKind, Message, Navigation, SettingChange};
use crate::config::ThemeMode;
use crate::shortcuts::Action as ShortcutAction;
use crate::ui::components::toolbar::color_selector;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let palette = theme.ui_palette();
    let config = &state.config;

    let general = settings_section(
        &theme,
        "General",
        "Startup, window behaviour, and note defaults.",
        column![
            toggle_setting(
                &theme,
                "Launch on system startup",
                "Start Softfern Notes when you sign in.",
                config.general.launch_on_startup,
                SettingChange::LaunchStartup,
            ),
            toggle_setting(
                &theme,
                "Minimize to system tray",
                "Keep the application running in the tray when supported.",
                config.general.minimize_to_tray && crate::platform::tray_supported(),
                SettingChange::MinimizeTray,
            ),
            toggle_setting(
                &theme,
                "Restore open sticky notes",
                "Reopen detached notes from the previous session.",
                config.general.restore_open_notes,
                SettingChange::RestoreNotes,
            ),
            toggle_setting(
                &theme,
                "Confirm before deleting notes",
                "Ask before moving a note to Trash or deleting it permanently.",
                config.general.confirm_delete,
                SettingChange::ConfirmDelete,
            ),
            text_setting(
                &theme,
                "Default note title",
                "Used when a new note has no title yet.",
                &config.general.default_title,
                "Untitled note",
                SettingChange::DefaultTitle,
            ),
            slider_setting(
                &theme,
                "Autosave delay",
                "How long typing pauses before the note is saved.",
                config.general.autosave_ms as u16,
                SliderSpec {
                    range: 200..=5000,
                    step: 100,
                    display: |value| format!("{value} ms"),
                },
                |value| SettingChange::Autosave(u64::from(value)),
            ),
        ]
        .spacing(theme.space(Space::Lg)),
    );

    let appearance = settings_section(
        &theme,
        "Appearance",
        "Theme, typography, and accessibility.",
        column![
            setting_row(
                &theme,
                "Theme",
                "Follow the operating system or choose a fixed mode.",
                dropdown(
                    &theme,
                    ThemeMode::all().to_vec(),
                    Some(config.appearance.theme),
                    |mode| Message::Setting(SettingChange::Theme(mode)),
                ),
            ),
            setting_row(
                &theme,
                "Accent colour",
                "Fern green is the default Softfern accent.",
                color_selector(&theme, &config.appearance.accent, |color| {
                    Message::Setting(SettingChange::Accent(color))
                }),
            ),
            text_setting(
                &theme,
                "Accent hex",
                "Use a six-digit hex colour for precise branding.",
                &config.appearance.accent,
                "#2F7044",
                SettingChange::Accent,
            ),
            text_setting(
                &theme,
                "Interface font",
                "Any installed family; known families map to native fonts.",
                &config.appearance.font_family,
                "SansSerif",
                SettingChange::FontFamily,
            ),
            slider_setting(
                &theme,
                "Interface font size",
                "Adjusts Softfern typography roles together.",
                config.appearance.font_size,
                SliderSpec {
                    range: 10..=28,
                    step: 1,
                    display: |value| format!("{value} px"),
                },
                SettingChange::FontSize,
            ),
            slider_setting(
                &theme,
                "Interface scaling",
                "Scales the whole native window, including editor text.",
                (config.appearance.ui_scale * 100.0) as u16,
                SliderSpec {
                    range: 75..=200,
                    step: 5,
                    display: |value| format!("{value}%"),
                },
                |value| SettingChange::Scale(f32::from(value) / 100.0),
            ),
            slider_setting(
                &theme,
                "Window opacity",
                "Applies to sticky windows where the platform supports it.",
                (config.appearance.window_opacity * 100.0) as u16,
                SliderSpec {
                    range: 35..=100,
                    step: 5,
                    display: |value| format!("{value}%"),
                },
                |value| SettingChange::WindowOpacity(f32::from(value) / 100.0),
            ),
            toggle_setting(
                &theme,
                "Compact spacing",
                "Use a denser spacing and radius scale.",
                config.appearance.compact,
                SettingChange::Compact,
            ),
            toggle_setting(
                &theme,
                "Animations",
                "Allow Softfern UI transition durations.",
                config.appearance.animations,
                SettingChange::Animations,
            ),
            toggle_setting(
                &theme,
                "High contrast",
                "Strengthen borders and remove low-contrast muted text.",
                config.appearance.high_contrast,
                SettingChange::HighContrast,
            ),
            setting_row(
                &theme,
                "Default note colour",
                "Applied to new notes; existing note colours are preserved.",
                color_selector(&theme, &config.general.default_color, |color| {
                    Message::Setting(SettingChange::DefaultColor(color))
                }),
            ),
            text_setting(
                &theme,
                "Default note colour hex",
                "A six-digit hex colour for the paper tint.",
                &config.general.default_color,
                "#F1F5EC",
                SettingChange::DefaultColor,
            ),
        ]
        .spacing(theme.space(Space::Lg)),
    );

    let editor = settings_section(
        &theme,
        "Editor",
        "Writing comfort and Markdown behaviour.",
        column![
            toggle_setting(
                &theme,
                "Word wrapping",
                "Wrap long lines to the editor width.",
                config.editor.word_wrap,
                SettingChange::WordWrap,
            ),
            toggle_setting(
                &theme,
                "Show word count",
                "Display the number of words in the editor footer.",
                config.editor.show_word_count,
                SettingChange::ShowWords,
            ),
            toggle_setting(
                &theme,
                "Show character count",
                "Display the number of characters in the editor footer.",
                config.editor.show_char_count,
                SettingChange::ShowChars,
            ),
            toggle_setting(
                &theme,
                "Markdown preview available",
                "Enable the preview toggle in the editor toolbar.",
                config.editor.markdown_preview,
                SettingChange::MarkdownPreview,
            ),
            text_setting(
                &theme,
                "Editor font",
                "Any installed family, including monospace fonts.",
                &config.editor.font_family,
                "SansSerif",
                SettingChange::EditorFont,
            ),
            slider_setting(
                &theme,
                "Editor font size",
                "Independent from interface typography.",
                config.editor.font_size,
                SliderSpec {
                    range: 9..=32,
                    step: 1,
                    display: |value| format!("{value} px"),
                },
                SettingChange::EditorFontSize,
            ),
            slider_setting(
                &theme,
                "Line spacing",
                "Multiplier applied to the editor line height.",
                (config.editor.line_spacing * 100.0) as u16,
                SliderSpec {
                    range: 100..=250,
                    step: 5,
                    display: |value| format!("{:.2}", f32::from(value) / 100.0),
                },
                |value| SettingChange::LineSpacing(f32::from(value) / 100.0),
            ),
        ]
        .spacing(theme.space(Space::Lg)),
    );

    let mut shortcuts = column![]
        .spacing(theme.space(Space::Sm))
        .width(Length::Fill);
    for action in ShortcutAction::all() {
        let combo = crate::shortcuts::combo_for(&config.shortcuts, *action);
        let id = action.id().to_owned();
        shortcuts = shortcuts.push(
            row![
                text::body(&theme, action.label()).width(Length::Fill),
                button(&theme, combo)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press(Message::OpenDialog(DialogKind::Shortcut { action: id })),
            ]
            .spacing(theme.space(Space::Sm))
            .align_y(Alignment::Center),
        );
    }
    let keyboard = settings_section(
        &theme,
        "Keyboard shortcuts",
        "Click a shortcut to record a different combination.",
        shortcuts,
    );

    let data = settings_section(
        &theme,
        "Data and privacy",
        "All notes remain on this device. There is no telemetry, accounts, or background network access.",
        column![
            toggle_setting(
                &theme,
                "Automatic backups",
                "Create local database snapshots on a schedule.",
                config.data.automatic_backups,
                SettingChange::AutoBackups,
            ),
            slider_setting(
                &theme,
                "Backup interval",
                "Time between automatic local backups.",
                config.data.backup_interval_hours as u16,
                SliderSpec {
                    range: 1..=168,
                    step: 1,
                    display: |value| format!("{value} h"),
                },
                |value| SettingChange::BackupInterval(u64::from(value)),
            ),
            text_setting(
                &theme,
                "Backup location",
                "Leave empty to use the application data folder.",
                config.data.backup_location.as_deref().unwrap_or(""),
                "Use application data folder",
                SettingChange::BackupLocation,
            ),
            row![
                button(&theme, "Import notes")
                    .icon(Icon::Download)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press(Message::ImportFiles),
                button(&theme, "Export all")
                    .icon(Icon::Upload)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press(Message::ExportAll),
                button(&theme, "Create backup")
                    .icon(Icon::Save)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press(Message::BackupNow),
                button(&theme, "Restore backup")
                    .icon(Icon::History)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press(Message::RestoreBackupDialog),
            ]
            .spacing(theme.space(Space::Sm))
            .wrap(),
            row![
                button(&theme, "Open data folder")
                    .icon(Icon::FolderOpen)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press(Message::OpenDataFolder),
                button(&theme, "Empty trash")
                    .icon(Icon::Trash)
                    .variant(ButtonVariant::Danger)
                    .size(ControlSize::Small)
                    .on_press(Message::EmptyTrash),
                button(&theme, "Reset settings")
                    .icon(Icon::Refresh)
                    .variant(ButtonVariant::Danger)
                    .size(ControlSize::Small)
                    .on_press(Message::OpenDialog(DialogKind::ResetSettings)),
            ]
            .spacing(theme.space(Space::Sm))
            .wrap(),
        ]
        .spacing(theme.space(Space::Lg)),
    );

    let updates = settings_section(
        &theme,
        "Updates and support",
        "Network access only happens when you explicitly check for updates or open a link.",
        column![
            text_setting(
                &theme,
                "Repository URL",
                "GitHub repository used for optional update checks and issue reports.",
                &config.repository_url,
                "https://github.com/Softfern/Softfern-Notes",
                SettingChange::Repository,
            ),
            row![
                button(&theme, "Check for updates")
                    .icon(Icon::Refresh)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press(Message::CheckUpdates),
                button(&theme, "Report an issue")
                    .icon(Icon::Bug)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Small)
                    .on_press_maybe(report_issue(state)),
                button(&theme, "About Softfern Notes")
                    .icon(Icon::Info)
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Small)
                    .on_press(Message::Navigate(Navigation::About)),
            ]
            .spacing(theme.space(Space::Sm))
            .wrap(),
            text::caption(&theme, state.update_status.as_deref().unwrap_or("")),
            text::caption(
                &theme,
                format!(
                    "Softfern Notes {} · MIT License · Built with Softfern Core",
                    crate::APP_VERSION
                ),
            )
            .color(palette.text_muted),
        ]
        .spacing(theme.space(Space::Md)),
    );

    settings_page(
        &theme,
        "Settings",
        "Customize Softfern Notes. Changes are saved immediately and remain local to this device.",
        column![general, appearance, editor, keyboard, data, updates]
            .spacing(theme.space(Space::Xl))
            .width(Length::Fill),
    )
}

fn report_issue(state: &crate::app::AppState) -> Option<Message> {
    crate::config::repository_url(&state.config)
        .map(|url| Message::LinkClicked(format!("{url}/issues/new")))
}

fn toggle_setting(
    theme: &softfern_core::ui::theme::Theme,
    title: &'static str,
    description: &'static str,
    value: bool,
    change: fn(bool) -> SettingChange,
) -> Element<'static, Message> {
    setting_row(
        theme,
        title,
        description,
        switch(theme, value, "").on_toggle(move |value| Message::Setting(change(value))),
    )
    .into()
}

fn text_setting<'a>(
    theme: &softfern_core::ui::theme::Theme,
    title: &'static str,
    description: &'static str,
    value: &'a str,
    placeholder: &'static str,
    change: impl Fn(String) -> SettingChange + 'static,
) -> Element<'a, Message> {
    setting_row(
        theme,
        title,
        description,
        text_input(theme, placeholder, value)
            .on_input(move |value| Message::Setting(change(value)))
            .width(Length::Fixed(280.0)),
    )
    .into()
}

struct SliderSpec {
    range: std::ops::RangeInclusive<u16>,
    step: u16,
    display: fn(u16) -> String,
}

fn slider_setting(
    theme: &softfern_core::ui::theme::Theme,
    title: &'static str,
    description: &'static str,
    value: u16,
    spec: SliderSpec,
    change: fn(u16) -> SettingChange,
) -> Element<'static, Message> {
    let SliderSpec {
        range,
        step,
        display,
    } = spec;
    setting_row(
        theme,
        title,
        description,
        row![
            slider(range, value, move |value| Message::Setting(change(value)))
                .step(step)
                .width(Length::Fixed(180.0)),
            text::caption(theme, display(value)).width(Length::Fixed(64.0)),
        ]
        .spacing(theme.space(Space::Sm))
        .align_y(Alignment::Center),
    )
    .into()
}
