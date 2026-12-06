//! Compact formatting toolbar shared by the main editor and sticky windows.

use iced::widget::{button as iced_button, container, row};
use iced::{Background, Border, Element, Length, Shadow};
use softfern_core::icons::Icon;
use softfern_core::ui::theme::{
    ControlSize, RadiusToken, Space, Theme, mix, readable_text,
};
use softfern_core::ui::{ButtonVariant, button, icon_button, text, toolbar, tooltip};

use crate::app::{FormatAction, Message};
use crate::config::parse_color;

const NOTE_COLORS: &[&str] = &[
    "#F1F5EC", "#FDF3D8", "#FCE4DE", "#E4EEF8", "#EFE5F5", "#F4F4F4",
];

pub fn formatting<'a>(
    theme: &Theme,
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

    let mut tools = row![]
        .spacing(theme.space(Space::Xs))
        .align_y(iced::Alignment::Center);

    tools = tools
        .push(
            icon_button(theme, Icon::Undo)
                .tooltip("Undo (Ctrl+Z)")
                .size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(wrap(FormatAction::Undo)),
        )
        .push(
            icon_button(theme, Icon::Redo)
                .tooltip("Redo (Ctrl+Y)")
                .size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(wrap(FormatAction::Redo)),
        )
        .push(separator(theme))
        .push(tooltip(
            theme,
            button(theme, "B")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Small)
                .on_press(wrap(FormatAction::Bold)),
            "Bold (Ctrl+B)",
            None,
        ))
        .push(tooltip(
            theme,
            button(theme, "I")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Small)
                .on_press(wrap(FormatAction::Italic)),
            "Italic (Ctrl+I)",
            None,
        ))
        .push(
            icon_button(theme, Icon::CheckSquare)
                .tooltip("Checklist")
                .size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(wrap(FormatAction::Checklist)),
        )
        .push(separator(theme));

    if sticky_id.is_none() {
        tools = tools.push(
            icon_button(theme, Icon::Search)
                .tooltip("Find and replace (Ctrl+H)")
                .size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(Message::ToggleFindReplace),
        );
    }

    tools = tools.push(
        icon_button(
            theme,
            if editor.preview {
                Icon::ViewOff
            } else {
                Icon::Eye
            },
        )
        .tooltip("Toggle Markdown preview")
        .size(ControlSize::Small)
        .variant(if editor.preview {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Ghost
        })
        .on_press(match sticky_id {
            Some(id) => Message::StickyPreview(id.to_owned()),
            None => Message::TogglePreview,
        }),
    );

    toolbar(theme, tools).into()
}

fn separator<'a>(theme: &Theme) -> Element<'a, Message> {
    container(iced::widget::Space::new().width(1).height(16))
        .style({
            let color = theme.ui_palette().border;
            move |_iced_theme| iced::widget::container::Style {
                background: Some(Background::Color(color)),
                ..iced::widget::container::Style::default()
            }
        })
        .into()
}

/// Six understated note colours. The active swatch is marked with a check.
pub fn color_selector<'a>(
    theme: &Theme,
    current: &str,
    on_pick: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let mut swatches = row![text::caption(theme, "Color")]
        .spacing(theme.space(Space::Xs))
        .align_y(iced::Alignment::Center);

    for color in NOTE_COLORS {
        let swatch = parse_color(color);
        let active = current.eq_ignore_ascii_case(color);
        let check: Element<'_, Message> = if active {
            Icon::CheckCircle.view::<Message>(12.0, readable_text(swatch))
        } else {
            iced::widget::Space::new().width(12).height(12).into()
        };
        let theme_for_style = theme.clone();
        let control = iced_button(
            container(check)
                .width(18)
                .height(18)
                .center_x(Length::Fixed(18.0))
                .center_y(Length::Fixed(18.0)),
        )
        .padding(0)
        .style(move |_iced_theme, status| {
            let palette = theme_for_style.ui_palette();
            let hovered = matches!(
                status,
                iced::widget::button::Status::Hovered
                    | iced::widget::button::Status::Pressed
            );
            iced::widget::button::Style {
                background: Some(Background::Color(if hovered {
                    mix(swatch, palette.text, 0.08)
                } else {
                    swatch
                })),
                text_color: readable_text(swatch),
                border: Border {
                    color: if active {
                        palette.accent
                    } else {
                        palette.border_strong
                    },
                    width: if active { 2.0 } else { 1.0 },
                    radius: theme_for_style.radius(RadiusToken::Pill).into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .on_press(on_pick((*color).to_owned()));
        swatches = swatches.push(control);
    }

    swatches.into()
}
