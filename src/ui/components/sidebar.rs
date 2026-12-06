//! Collapsible navigation sidebar built from Softfern UI controls.

use iced::widget::{column, container, row, scrollable};
use iced::{Alignment, Element, Length};
use softfern_core::icons::Icon;
use softfern_core::ui::theme::{ControlSize, Space, Theme};
use softfern_core::ui::{ButtonVariant, button, icon_button, sidebar_with_width, text};

use crate::app::{DialogKind, Message, Navigation};
use crate::database::repository;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let theme = state.theme();
    let collapsed = state.sidebar_collapsed;
    let width = if collapsed {
        72.0
    } else {
        f32::from(state.sidebar_width).max(200.0)
    };

    let logo: Element<'_, Message> = if collapsed {
        Icon::Leaf.view::<Message>(
            theme.control_icon_size(ControlSize::Medium),
            theme.ui_palette().accent,
        )
    } else {
        row![
            Icon::Leaf.view::<Message>(
                theme.control_icon_size(ControlSize::Medium),
                theme.ui_palette().accent,
            ),
            text::title(&theme, "Softfern Notes"),
        ]
        .spacing(theme.space(Space::Sm))
        .align_y(Alignment::Center)
        .into()
    };

    let toggle = icon_button(&theme, Icon::SidebarLeft)
        .tooltip(if collapsed {
            "Expand sidebar"
        } else {
            "Collapse sidebar"
        })
        .size(ControlSize::Small)
        .on_press(Message::ToggleSidebar);

    let header = row![logo, iced::widget::Space::new().width(Length::Fill), toggle]
        .spacing(theme.space(Space::Xs))
        .align_y(Alignment::Center)
        .padding(iced::Padding {
            top: 0.0,
            right: 0.0,
            bottom: theme.space(Space::Sm),
            left: 0.0,
        });

    let mut nav = column![]
        .spacing(theme.space(Space::Xs))
        .width(Length::Fill);

    for (destination, icon, label) in [
        (Navigation::All, Icon::Note, "All notes"),
        (Navigation::Recent, Icon::Clock, "Recent notes"),
        (Navigation::Pinned, Icon::Star, "Pinned notes"),
        (Navigation::Archive, Icon::Archive, "Archive"),
        (Navigation::Trash, Icon::Trash, "Trash"),
    ] {
        nav = nav.push(nav_item(
            &theme,
            &state.navigation,
            icon,
            label,
            destination,
            collapsed,
        ));
    }

    if !collapsed {
        nav = nav.push(section_header(
            &theme,
            "Folders",
            Message::OpenDialog(DialogKind::NewFolder),
        ));
        for folder in &state.folders {
            let count = state
                .database
                .with(|conn| repository::folder_note_count(conn, &folder.id))
                .unwrap_or(0);
            let destination = Navigation::Folder(folder.id.clone());
            let active = state.navigation == destination;
            nav = nav.push(managed_item(
                &theme,
                Icon::Folder,
                format!("{}  ·  {}", folder.name, count),
                destination,
                DialogKind::ManageFolder {
                    id: folder.id.clone(),
                    color: folder.color.clone(),
                },
                active,
            ));
        }
        if state.folders.is_empty() {
            nav = nav.push(empty_hint(&theme, "No folders yet"));
        }

        nav = nav.push(section_header(
            &theme,
            "Tags",
            Message::OpenDialog(DialogKind::NewTag),
        ));
        for tag in &state.tags {
            let destination = Navigation::Tag(tag.id.clone());
            let active = state.navigation == destination;
            nav = nav.push(managed_item(
                &theme,
                Icon::Tag,
                tag.name.clone(),
                destination,
                DialogKind::ManageTag {
                    id: tag.id.clone(),
                    color: tag.color.clone(),
                },
                active,
            ));
        }
        if state.tags.is_empty() {
            nav = nav.push(empty_hint(&theme, "No tags yet"));
        }
    }

    let footer = column![
        nav_item(
            &theme,
            &state.navigation,
            Icon::Settings,
            "Settings",
            Navigation::Settings,
            collapsed
        ),
        nav_item(
            &theme,
            &state.navigation,
            Icon::Info,
            "About",
            Navigation::About,
            collapsed
        ),
        if collapsed {
            Element::from(iced::widget::Space::new().height(0))
        } else {
            row![
                icon_button(&theme, Icon::ChevronLeft)
                    .tooltip("Narrow sidebar")
                    .size(ControlSize::Small)
                    .on_press(Message::SidebarWidth(-12)),
                icon_button(&theme, Icon::ChevronRight)
                    .tooltip("Widen sidebar")
                    .size(ControlSize::Small)
                    .on_press(Message::SidebarWidth(12)),
            ]
            .spacing(theme.space(Space::Xs))
            .into()
        },
    ]
    .spacing(theme.space(Space::Xs))
    .width(Length::Fill);

    let content = column![header, scrollable(nav).height(Length::Fill), footer,]
        .spacing(theme.space(Space::Sm))
        .width(Length::Fill)
        .height(Length::Fill);

    sidebar_with_width(&theme, width, content).into()
}

fn nav_item<'a>(
    theme: &Theme,
    current: &Navigation,
    icon: Icon,
    label: &'a str,
    destination: Navigation,
    collapsed: bool,
) -> Element<'a, Message> {
    let active = current == &destination;
    nav_item_state(
        theme,
        icon,
        label.to_owned(),
        destination,
        collapsed,
        active,
    )
}

fn nav_item_state(
    theme: &Theme,
    icon: Icon,
    label: String,
    destination: Navigation,
    collapsed: bool,
    active: bool,
) -> Element<'static, Message> {
    let variant = if active {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Ghost
    };
    if collapsed {
        icon_button(theme, icon)
            .tooltip(label)
            .variant(variant)
            .size(ControlSize::Small)
            .on_press(Message::Navigate(destination))
            .into()
    } else {
        button(theme, label)
            .icon(icon)
            .variant(variant)
            .size(ControlSize::Small)
            .width(Length::Fill)
            .on_press(Message::Navigate(destination))
            .into()
    }
}

fn section_header<'a>(
    theme: &Theme,
    title: &'a str,
    add: Message,
) -> Element<'a, Message> {
    row![
        text::caption(theme, title),
        iced::widget::Space::new().width(Length::Fill),
        icon_button(theme, Icon::Add)
            .tooltip(format!("Create {title}"))
            .size(ControlSize::Small)
            .on_press(add),
    ]
    .spacing(theme.space(Space::Xs))
    .align_y(Alignment::Center)
    .padding(iced::Padding {
        top: theme.space(Space::Sm),
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    })
    .into()
}

fn empty_hint<'a>(theme: &Theme, label: &'a str) -> Element<'a, Message> {
    container(text::caption(theme, label))
        .padding(iced::Padding::from([0.0, theme.space(Space::Sm)]))
        .into()
}

fn managed_item<'a>(
    theme: &Theme,
    icon: Icon,
    label: String,
    destination: Navigation,
    dialog: DialogKind,
    active: bool,
) -> Element<'a, Message> {
    row![
        nav_item_state(theme, icon, label, destination, false, active),
        icon_button(theme, Icon::MoreHorizontal)
            .tooltip("Rename, recolour, or delete")
            .size(ControlSize::Small)
            .on_press(Message::OpenDialog(dialog)),
    ]
    .spacing(theme.space(Space::Xs))
    .align_y(Alignment::Center)
    .into()
}
