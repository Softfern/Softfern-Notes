//! Reusable buttons. Every icon-only button gets a tooltip by construction.

use iced::widget::{button, text, tooltip};
use iced::{Element, Length};

use super::icon::{self, Icon};
use crate::themes::{AppPalette, ButtonKind, button_style, flat_style};

/// An icon-only button with a tooltip and consistent hover/disabled states.
pub fn icon_button<'a, Message: Clone + 'a>(
    icon: Icon,
    tip: &'static str,
    size: u16,
    palette: AppPalette,
    kind: ButtonKind,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let icon_view = icon::view::<Message>(icon, size, icon_color(palette, kind));
    let mut control = button(icon_view)
        .padding(if palette.compact { 5 } else { 7 })
        .width(Length::Shrink)
        .height(Length::Shrink)
        .style(move |_theme, status| button_style(palette, kind, status, 6.0));
    if let Some(message) = on_press {
        control = control.on_press(message);
    } else {
        control = control.style(move |_theme, _status| {
            let mut style = button_style(palette, kind, button::Status::Disabled, 6.0);
            style.background = None;
            style
        });
    }

    tooltip(
        control,
        text(tip).size(12).color(palette.muted),
        tooltip::Position::Bottom,
    )
    .style(move |_theme| flat_style(palette.elevated, 4.0))
    .gap(6)
    .into()
}

fn icon_color(palette: AppPalette, kind: ButtonKind) -> iced::Color {
    match kind {
        ButtonKind::Primary => palette.on_accent,
        ButtonKind::Active => palette.accent,
        ButtonKind::Danger => palette.danger,
        ButtonKind::Ghost | ButtonKind::Secondary => palette.text,
    }
}

/// A compact labelled button.
pub fn label_button<'a, Message: Clone + 'a>(
    label: &'static str,
    leading: Option<Icon>,
    palette: AppPalette,
    kind: ButtonKind,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let mut content = iced::widget::row![]
        .spacing(6)
        .align_y(iced::Alignment::Center);
    if let Some(icon) = leading {
        content =
            content.push(icon::view::<Message>(icon, 15, icon_color(palette, kind)));
    }
    content = content.push(text(label).size(13));

    let mut control = button(content)
        .padding([6, 10])
        .style(move |_theme, status| button_style(palette, kind, status, 6.0));
    if let Some(message) = on_press {
        control = control.on_press(message);
    }
    control.into()
}
