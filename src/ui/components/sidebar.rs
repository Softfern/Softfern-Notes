//! Collapsible navigation sidebar.

use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};

use super::button::icon_button;
use super::icon::{Icon, view as icon};
use crate::app::{Message, Navigation};
use crate::database::repository;
use crate::themes::{ButtonKind, button_style, pad};

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let width = if state.sidebar_collapsed {
        52.0
    } else {
        f32::from(state.sidebar_width)
    };

    let logo: Element<'_, Message> = row![
        icon::<Message>(Icon::Note, 18, palette.accent),
        if state.sidebar_collapsed {
            Element::from(iced::widget::Space::new().width(0))
        } else {
            Element::from(text("Softfern Notes").size(14).color(palette.text))
        },
    ]
    .spacing(9)
    .align_y(Alignment::Center)
    .into();

    let toggle = icon_button(
        Icon::SidebarLeft,
        "Collapse sidebar",
        14,
        palette,
        ButtonKind::Ghost,
        Some(Message::ToggleSidebar),
    );

    let header = row![logo, iced::widget::Space::new().width(Length::Fill), toggle]
        .spacing(4)
        .align_y(Alignment::Center)
        .padding([10, 10]);

    let mut nav = column![].spacing(2).width(Length::Fill);

    let primary: &[(Navigation, Icon, &'static str)] = &[
        (Navigation::All, Icon::Note, "All notes"),
        (Navigation::Recent, Icon::Clock, "Recent notes"),
        (Navigation::Pinned, Icon::Pin, "Pinned notes"),
        (Navigation::Archive, Icon::Archive, "Archive"),
        (Navigation::Trash, Icon::Trash, "Trash"),
    ];
    for (navigation, glyph, label) in primary {
        nav = nav.push(nav_item(state, *glyph, label, navigation));
    }

    if !state.sidebar_collapsed {
        nav = nav.push(section_header(
            palette,
            "Folders",
            Some(Message::OpenDialog(crate::app::DialogKind::NewFolder)),
        ));
        for folder in &state.folders {
            let count = state
                .database
                .with(|conn| repository::folder_note_count(conn, &folder.id))
                .unwrap_or(0);
            let label = format!("{}  {}", folder.name, count);
            nav = nav.push(managed_item(
                state,
                Icon::Folder,
                label,
                Navigation::Folder(folder.id.clone()),
                crate::app::DialogKind::ManageFolder {
                    id: folder.id.clone(),
                    color: folder.color.clone(),
                },
            ));
        }
        if state.folders.is_empty() {
            nav = nav.push(text("No folders yet").size(11).color(palette.muted));
        }

        nav = nav.push(section_header(
            palette,
            "Tags",
            Some(Message::OpenDialog(crate::app::DialogKind::NewTag)),
        ));
        for tag in &state.tags {
            nav = nav.push(managed_item(
                state,
                Icon::Tag,
                tag.name.clone(),
                Navigation::Tag(tag.id.clone()),
                crate::app::DialogKind::ManageTag {
                    id: tag.id.clone(),
                    color: tag.color.clone(),
                },
            ));
        }
        if state.tags.is_empty() {
            nav = nav.push(text("No tags yet").size(11).color(palette.muted));
        }
    }

    let settings = nav_item(state, Icon::Settings, "Settings", &Navigation::Settings);

    let resizer: Element<'_, Message> = if state.sidebar_collapsed {
        Element::from(iced::widget::Space::new().height(0))
    } else {
        row![
            icon_button(
                Icon::Minimize,
                "Narrow sidebar",
                12,
                palette,
                ButtonKind::Ghost,
                Some(Message::SidebarWidth(-12))
            ),
            icon_button(
                Icon::Expand,
                "Widen sidebar",
                12,
                palette,
                ButtonKind::Ghost,
                Some(Message::SidebarWidth(12))
            ),
        ]
        .spacing(2)
        .into()
    };

    let content = column![
        header,
        scrollable(nav).height(Length::Fill),
        container(settings).padding([6, 10]),
        container(resizer).padding(pad(0, 10, 8, 10)),
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    container(content)
        .width(width)
        .height(Length::Fill)
        .style(move |_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(palette.elevated)),
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: 0.0.into(),
            },
            ..iced::widget::container::Style::default()
        })
        .into()
}

fn section_header<'a>(
    palette: crate::themes::AppPalette,
    title: &'a str,
    add: Option<Message>,
) -> Element<'a, Message> {
    row![
        text(title).size(11).color(palette.muted),
        iced::widget::Space::new().width(Length::Fill),
        icon_button(Icon::Add, "Create", 12, palette, ButtonKind::Ghost, add),
    ]
    .spacing(2)
    .align_y(Alignment::Center)
    .padding(pad(10, 10, 2, 10))
    .into()
}

fn nav_item<'a>(
    state: &'a crate::app::AppState,
    glyph: Icon,
    label: &'static str,
    destination: &Navigation,
) -> Element<'a, Message> {
    let owned = destination.clone();
    nav_item_text(state, glyph, label.to_owned(), owned)
}

fn nav_item_text(
    state: &crate::app::AppState,
    glyph: Icon,
    label: String,
    destination: Navigation,
) -> Element<'_, Message> {
    let palette = state.palette();
    let active = state.navigation == destination;
    let kind = if active {
        ButtonKind::Active
    } else {
        ButtonKind::Ghost
    };
    let content: Element<'_, Message> = if state.sidebar_collapsed {
        icon::<Message>(
            glyph,
            16,
            if active { palette.accent } else { palette.text },
        )
    } else {
        row![
            icon::<Message>(
                glyph,
                15,
                if active {
                    palette.accent
                } else {
                    palette.muted
                }
            ),
            text(label).size(12).color(if active {
                palette.accent
            } else {
                palette.text
            }),
        ]
        .spacing(9)
        .align_y(Alignment::Center)
        .into()
    };
    button(content)
        .width(Length::Fill)
        .padding(if palette.compact { 6 } else { 8 })
        .style(move |_theme, status| button_style(palette, kind, status, 6.0))
        .on_press(Message::Navigate(destination))
        .into()
}

fn managed_item(
    state: &crate::app::AppState,
    glyph: Icon,
    label: String,
    destination: Navigation,
    dialog: crate::app::DialogKind,
) -> Element<'_, Message> {
    let palette = state.palette();
    row![
        nav_item_text(state, glyph, label, destination),
        icon_button(
            Icon::More,
            "Rename, recolour or delete",
            11,
            palette,
            ButtonKind::Ghost,
            Some(Message::OpenDialog(dialog)),
        ),
    ]
    .spacing(2)
    .align_y(Alignment::Center)
    .into()
}
