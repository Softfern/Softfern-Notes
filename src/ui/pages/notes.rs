//! Notes list with search, sorting, context menu, and list/grid layouts.

use iced::widget::{column, container, grid, scrollable};
use iced::{Alignment, Element, Length, Point};
use softfern_core::icons::Icon;
use softfern_core::ui::theme::{ControlSize, Space};
use softfern_core::ui::{
    ButtonVariant, ContextMenuItem, button, context_menu, context_menu_layer,
    icon_button, search_bar, text,
};

use crate::app::{Message, Navigation, SortMode, ViewMode};
use crate::ui::components::empty_state::empty_state;
use crate::ui::components::note_card;

pub fn view(state: &crate::app::AppState) -> Element<'_, Message> {
    let theme = state.theme();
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
        Navigation::About => "About",
    };

    let next_sort = match state.sort {
        SortMode::Modified => SortMode::Created,
        SortMode::Created => SortMode::Title,
        SortMode::Title => SortMode::Modified,
    };

    let header = column![
        iced::widget::row![
            column![
                text::title(&theme, title),
                text::caption(
                    &theme,
                    format!(
                        "{} {}",
                        state.notes.len(),
                        if state.notes.len() == 1 {
                            "note"
                        } else {
                            "notes"
                        }
                    )
                ),
            ]
            .spacing(theme.space(Space::Xs)),
            iced::widget::Space::new().width(Length::Fill),
            button(&theme, "New note")
                .icon(Icon::Add)
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Small)
                .on_press(Message::NewNote),
        ]
        .spacing(theme.space(Space::Sm))
        .align_y(Alignment::Center),
        search_bar(&theme, &state.search)
            .placeholder("Search notes")
            .on_input(Message::Search)
            .on_clear(Message::Search(String::new()))
            .width(Length::Fill),
        iced::widget::row![
            button(&theme, state.sort.label())
                .icon(Icon::Sort)
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Small)
                .on_press(Message::Sort(next_sort)),
            iced::widget::Space::new().width(Length::Fill),
            icon_button(&theme, Icon::Menu)
                .tooltip("List view")
                .size(ControlSize::Small)
                .variant(if state.view == ViewMode::List {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_press(Message::View(ViewMode::List)),
            icon_button(&theme, Icon::Grip)
                .tooltip("Grid view")
                .size(ControlSize::Small)
                .variant(if state.view == ViewMode::Grid {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_press(Message::View(ViewMode::Grid)),
        ]
        .spacing(theme.space(Space::Xs))
        .align_y(Alignment::Center),
    ]
    .spacing(theme.space(Space::Sm))
    .width(Length::Fill);

    let cards: Vec<Element<'_, Message>> = state
        .notes
        .iter()
        .map(|note| note_card::view(state, note, state.view == ViewMode::Grid))
        .collect();

    let list: Element<'_, Message> = if cards.is_empty() {
        empty_state(
            &theme,
            Icon::Note,
            "No notes here yet",
            "Create a note and it will appear in this view.",
            Some(
                button(&theme, "Create a note")
                    .icon(Icon::Add)
                    .variant(ButtonVariant::Primary)
                    .on_press(Message::NewNote)
                    .into(),
            ),
        )
    } else {
        let content: Element<'_, Message> = match state.view {
            ViewMode::List => column(cards)
                .spacing(theme.space(Space::Xs))
                .width(Length::Fill)
                .into(),
            ViewMode::Grid => grid(cards)
                .columns(2)
                .spacing(theme.space(Space::Sm))
                .into(),
        };
        scrollable(content)
            .height(Length::Fill)
            .width(Length::Fill)
            .into()
    };

    let panel_theme = theme.clone();
    let base = container(
        column![header, list]
            .spacing(theme.space(Space::Md))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(f32::from(state.list_width))
    .height(Length::Fill)
    .padding(theme.space(Space::Md))
    .style(move |_iced_theme| softfern_core::ui::styles::panel(&panel_theme));

    let overlay = state
        .context_note
        .as_ref()
        .and_then(|id| state.note(id).map(|_| id.clone()))
        .map(|id| {
            let menu = context_menu_view(state, &id);
            (id, menu)
        });
    match overlay {
        Some((id, menu)) => {
            let index = state
                .notes
                .iter()
                .position(|note| note.id == id)
                .unwrap_or(0);
            let position = Point::new(12.0, (150.0 + index as f32 * 64.0).min(520.0));
            context_menu_layer(base, menu, position, Message::ContextNote(None))
        }
        None => base.into(),
    }
}

fn context_menu_view<'a>(
    state: &'a crate::app::AppState,
    id: &str,
) -> Element<'a, Message> {
    let theme = state.theme();
    let note = state.note(id);
    let pinned = note.is_some_and(|note| note.pinned);
    let trashed = note.is_some_and(|note| note.deleted);
    let archived = note.is_some_and(|note| note.archived);

    let mut items = vec![
        ContextMenuItem::new("Open", Message::SelectNote(id.to_owned())).icon(Icon::Note),
        ContextMenuItem::new(
            if pinned { "Unpin" } else { "Pin" },
            Message::TogglePin(id.to_owned()),
        )
        .icon(Icon::Star),
        ContextMenuItem::new("Open in sticky window", Message::OpenSticky(id.to_owned()))
            .icon(Icon::ExternalLink),
        ContextMenuItem::new("Duplicate", Message::Duplicate(id.to_owned()))
            .icon(Icon::Copy),
    ];

    if trashed {
        items.push(
            ContextMenuItem::new("Restore", Message::RestoreNote(id.to_owned()))
                .icon(Icon::History),
        );
        items.push(
            ContextMenuItem::new(
                "Delete permanently",
                Message::OpenDialog(crate::app::DialogKind::ConfirmDelete {
                    note_id: id.to_owned(),
                    permanent: true,
                }),
            )
            .icon(Icon::Delete)
            .danger(),
        );
    } else {
        items.push(
            ContextMenuItem::new(
                if archived { "Unarchive" } else { "Archive" },
                Message::ArchiveNote(id.to_owned()),
            )
            .icon(Icon::Archive),
        );
        items.push(
            ContextMenuItem::new("Move to trash", Message::TrashNote(id.to_owned()))
                .icon(Icon::Trash)
                .danger(),
        );
    }

    context_menu(&theme, items).width(220.0).into()
}
