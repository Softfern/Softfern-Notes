//! About page using the shared Softfern Core metadata and About components.

use iced::widget::row;
use iced::{Element, Length};
use softfern_core::icons::Icon;
use softfern_core::ui::theme::{ControlSize, Space};
use softfern_core::ui::{ButtonVariant, about_page, button, text, toolbar};

use crate::app::{Message, Navigation};

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let metadata = crate::metadata();
    let info = softfern_core::about_info(&metadata);
    let repository = crate::config::repository_url(&state.config)
        .unwrap_or_else(|| crate::DEFAULT_REPOSITORY.to_owned());

    let actions = row![
        button(&theme, "Check for updates")
            .icon(Icon::Refresh)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Small)
            .on_press(Message::CheckUpdates),
        button(&theme, "Report an issue")
            .icon(Icon::Bug)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Small)
            .on_press(Message::LinkClicked(format!("{repository}/issues/new"))),
        button(&theme, "Open repository")
            .icon(Icon::ExternalLink)
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Small)
            .on_press(Message::LinkClicked(repository)),
        button(&theme, "Repository settings")
            .icon(Icon::Settings)
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Small)
            .on_press(Message::Navigate(Navigation::Settings)),
        text::caption(&theme, state.update_status.as_deref().unwrap_or(""))
            .width(Length::Fill),
    ]
    .spacing(theme.space(Space::Sm))
    .align_y(iced::Alignment::Center);

    iced::widget::column![toolbar(&theme, actions), about_page(&theme, &info)]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}
