//! A compact empty state composed from Softfern tokens and icons.
//!
//! Softfern UI 0.1.0 ships an empty-state helper, but its icon badge expands
//! to fill the available height. This wrapper keeps the shared visual language
//! while constraining the badge to an icon-sized tile.

use iced::widget::{column, container};
use iced::{Alignment, Border, Element, Length};
use softfern_core::icons::Icon;
use softfern_core::ui::text;
use softfern_core::ui::theme::{RadiusToken, Space, Theme};

/// Builds a centered empty state with an optional action.
pub fn empty_state<'a, Message: 'a>(
    theme: &Theme,
    icon: Icon,
    title: impl Into<String>,
    description: impl Into<String>,
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let palette = theme.ui_palette();
    let icon_theme = theme.clone();
    let icon_tile = container(Icon::view::<Message>(icon, 28.0, palette.accent))
        .padding(theme.space(Space::Md))
        .style(move |_iced_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(
                icon_theme.ui_palette().accent_subtle,
            )),
            border: Border {
                color: icon_theme.ui_palette().border,
                width: 1.0,
                radius: icon_theme.radius(RadiusToken::Lg).into(),
            },
            ..iced::widget::container::Style::default()
        });

    let mut content = column![
        icon_tile,
        text::title(theme, title.into())
            .width(Length::Fill)
            .align_x(Alignment::Center),
        text::body(theme, description.into())
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .color(palette.text_secondary),
    ]
    .spacing(theme.space(Space::Md))
    .width(Length::Fill)
    .align_x(Alignment::Center);

    if let Some(action) = action {
        content = content.push(action);
    }

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .max_width(420.0)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .padding(theme.space(Space::Section))
        .into()
}
