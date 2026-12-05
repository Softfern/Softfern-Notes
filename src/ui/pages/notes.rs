//! Notes list with search, sorting, context menu and list/grid layouts.

use iced::widget::{button, column, container, row, scrollable, stack, text, text_input};
use iced::{Alignment, Element, Length};

use crate::app::{Message, Navigation, SortMode, ViewMode};
use crate::themes::{ButtonKind, button_style, pad, text_input_style};
use crate::ui::components::button::icon_button;
use crate::ui::components::icon::Icon;
use crate::ui::components::note_card;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let palette = state.palette();
    let title = match &state.navigation {
        Navigation::All => "All notes",
        Navigation::Recent => "Recent notes",
        Navigation::Pinned => "Pinned notes",
        Navigation::Folder(id) => state
            .folders
            .iter()
            .find(|folder| &folder.id == id)
            .map(|folder| folder.name.as_str())
            .unwrap_or("Folder"),
        Navigation::Tag(id) => state
            .tags
            .iter()
            .find(|tag| &tag.id == id)
            .map(|tag| tag.name.as_str())
            .unwrap_or("Tag"),
        Navigation::Archive => "Archive",
        Navigation::Trash => "Trash",
        Navigation::Settings => "Settings",
    };

    let search = text_input("Search notes...", &state.search)
        .id("search")
        .on_input(Message::Search)
        .padding(if palette.compact { 6 } else { 8 })
        .size(13)
        .style(move |_theme, status| {
            text_input_style(
                palette,
                matches!(status, iced::widget::text_input::Status::Focused { .. }),
            )
        });

    let next_sort = match state.sort {
        SortMode::Modified => SortMode::Created,
        SortMode::Created => SortMode::Title,
        SortMode::Title => SortMode::Modified,
    };
    let sort = button(
        row![
            crate::ui::components::icon::view::<Message>(Icon::Filter, 13, palette.muted),
            text(state.sort.label()).size(11).color(palette.muted),
        ]
        .spacing(3)
        .align_y(Alignment::Center),
    )
    .padding([4, 6])
    .style(move |_theme, status| {
        button_style(palette, ButtonKind::Secondary, status, 6.0)
    })
    .on_press(Message::Sort(next_sort));

    let view_toggle = row![
        icon_button(
            Icon::List,
            "List view",
            14,
            palette,
            if state.view == ViewMode::List {
                ButtonKind::Active
            } else {
                ButtonKind::Ghost
            },
            Some(Message::View(ViewMode::List)),
        ),
        icon_button(
            Icon::Grid,
            "Grid view",
            14,
            palette,
            if state.view == ViewMode::Grid {
                ButtonKind::Active
            } else {
                ButtonKind::Ghost
            },
            Some(Message::View(ViewMode::Grid)),
        ),
    ]
    .spacing(2);

    let header = column![
        row![
            text(title).size(14),
            iced::widget::Space::new().width(Length::Fill),
            icon_button(
                Icon::NewNote,
                "New note (Ctrl+N)",
                15,
                palette,
                ButtonKind::Primary,
                Some(Message::NewNote)
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .padding(pad(10, 10, 6, 10)),
        row![
            search,
            icon_button(
                Icon::Close,
                "Clear search",
                13,
                palette,
                ButtonKind::Ghost,
                if state.search.is_empty() {
                    None
                } else {
                    Some(Message::Search(String::new()))
                }
            )
        ]
        .spacing(4)
        .align_y(Alignment::Center)
        .padding(pad(0, 10, 6, 10)),
        row![
            sort,
            iced::widget::Space::new().width(Length::Fill),
            view_toggle
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .padding(pad(0, 10, 8, 10)),
    ];

    let cards: Vec<Element<'_, Message>> = state
        .notes
        .iter()
        .map(|note| note_card::view(state, note, state.view == ViewMode::Grid))
        .collect();

    let list: Element<'_, Message> = if cards.is_empty() {
        container(
            column![
                text("No notes here yet").size(13).color(palette.muted),
                button("Create a note")
                    .padding([6, 10])
                    .style(move |_theme, status| {
                        button_style(palette, ButtonKind::Secondary, status, 6.0)
                    })
                    .on_press(Message::NewNote),
            ]
            .spacing(10)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
    } else {
        let content: Element<'_, Message> = match state.view {
            ViewMode::List => column(cards).spacing(4).padding(pad(0, 8, 8, 8)).into(),
            ViewMode::Grid => {
                container(iced::widget::grid(cards).columns(190).spacing(6))
                    .padding(pad(0, 8, 8, 8))
                    .into()
            }
        };
        scrollable(content).height(Length::Fill).into()
    };

    let base = container(
        column![header, list]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(f32::from(state.list_width))
    .height(Length::Fill)
    .style(move |_theme| iced::widget::container::Style {
        text_color: None,
        background: Some(iced::Background::Color(palette.surface)),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..iced::widget::container::Style::default()
    });

    let overlay = state
        .context_note
        .as_ref()
        .map(|id| context_menu(state, id));
    match overlay {
        Some(menu) => stack![base, menu].into(),
        None => base.into(),
    }
}

fn context_menu<'a>(state: &crate::app::AppState, id: &'a str) -> Element<'a, Message> {
    let palette = state.palette();
    let note = state.note(id);
    let pinned = note.is_some_and(|note| note.pinned);
    let trashed = note.is_some_and(|note| note.deleted);
    let archived = note.is_some_and(|note| note.archived);

    let mut menu = column![].spacing(1).width(180).padding(4);
    menu = menu.push(context_item(
        "Open",
        Icon::Note,
        Message::SelectNote(id.to_owned()),
        palette,
    ));
    menu = menu.push(context_item(
        if pinned { "Unpin" } else { "Pin" },
        Icon::Pin,
        Message::TogglePin(id.to_owned()),
        palette,
    ));
    menu = menu.push(context_item(
        "Open in sticky window",
        Icon::Sticky,
        Message::OpenSticky(id.to_owned()),
        palette,
    ));
    menu = menu.push(context_item(
        "Duplicate",
        Icon::Copy,
        Message::Duplicate(id.to_owned()),
        palette,
    ));
    if trashed {
        menu = menu.push(context_item(
            "Restore",
            Icon::ArchiveRestore,
            Message::RestoreNote(id.to_owned()),
            palette,
        ));
        menu = menu.push(context_item(
            "Delete permanently",
            Icon::Delete,
            Message::OpenDialog(crate::app::DialogKind::ConfirmDelete {
                note_id: id.to_owned(),
                permanent: true,
            }),
            palette,
        ));
    } else {
        menu = menu.push(context_item(
            if archived { "Unarchive" } else { "Archive" },
            Icon::Archive,
            Message::ArchiveNote(id.to_owned()),
            palette,
        ));
        menu = menu.push(context_item(
            "Move to trash",
            Icon::Trash,
            Message::TrashNote(id.to_owned()),
            palette,
        ));
    }

    container(menu)
        .padding([1, 1])
        .style(move |_theme| iced::widget::container::Style {
            text_color: None,
            background: Some(iced::Background::Color(palette.surface)),
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: iced::Shadow::default(),
            snap: true,
        })
        .width(190)
        .align_x(Alignment::Start)
        .into()
}

fn context_item(
    label: &'static str,
    glyph: Icon,
    message: Message,
    palette: crate::themes::AppPalette,
) -> Element<'static, Message> {
    button(
        row![
            crate::ui::components::icon::view::<Message>(glyph, 14, palette.muted),
            text(label).size(12),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([6, 8])
    .style(move |_theme, status| button_style(palette, ButtonKind::Ghost, status, 4.0))
    .on_press(message)
    .into()
}
