//! Application state and Elm-style update loop.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::widget::text_editor;
use iced::{Point, Size, Subscription, Task, window};
use tracing::{error, info, warn};

use crate::config::{Config, ThemeMode};
use crate::database::Database;
use crate::database::repository::{self, WindowState};
use crate::models::{Folder, Note, Tag};
use crate::services::autosave::Autosave;
use crate::services::backup::BackupInfo;
use crate::services::updates::ReleaseInfo;
use crate::shortcuts::Action as ShortcutAction;
use crate::ui::windows::{main as main_window, sticky as sticky_window};
use crate::{Result, SoftfernError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Navigation {
    All,
    Recent,
    Pinned,
    Folder(String),
    Tag(String),
    Archive,
    Trash,
    Settings,
    About,
}

impl Navigation {
    pub fn label(&self) -> String {
        match self {
            Self::All => "All notes".to_owned(),
            Self::Recent => "Recent".to_owned(),
            Self::Pinned => "Pinned".to_owned(),
            Self::Folder(id) => format!("Folder:{id}"),
            Self::Tag(id) => format!("Tag:{id}"),
            Self::Archive => "Archive".to_owned(),
            Self::Trash => "Trash".to_owned(),
            Self::Settings => "Settings".to_owned(),
            Self::About => "About".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Modified,
    Created,
    Title,
}

impl SortMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Modified => "Last modified",
            Self::Created => "Date created",
            Self::Title => "Title",
        }
    }

    pub const ALL: &'static [Self] = &[Self::Modified, Self::Created, Self::Title];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    List,
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatAction {
    Bold,
    Italic,
    Checklist,
    Undo,
    Redo,
    SelectAll,
}

/// Editor state shared by the main editor and sticky windows.
#[derive(Debug)]
pub struct EditorState {
    pub note_id: Option<String>,
    pub title: String,
    pub content: text_editor::Content,
    pub undo: Vec<String>,
    pub redo: Vec<String>,
    pub color: String,
    pub preview: bool,
    pub find_visible: bool,
    pub find: String,
    pub replace: String,
}

impl EditorState {
    pub fn new(note: Option<&Note>, default_color: &str) -> Self {
        let (note_id, title, content, color) = match note {
            Some(note) => (
                Some(note.id.clone()),
                note.title.clone(),
                text_editor::Content::with_text(&note.content),
                note.color.clone(),
            ),
            None => (
                None,
                String::new(),
                text_editor::Content::new(),
                default_color.to_owned(),
            ),
        };
        Self {
            note_id,
            title,
            content,
            undo: Vec::new(),
            redo: Vec::new(),
            color,
            preview: false,
            find_visible: false,
            find: String::new(),
            replace: String::new(),
        }
    }

    pub fn text(&self) -> String {
        self.content.text()
    }

    pub fn words(&self) -> usize {
        self.text().split_whitespace().count()
    }

    pub fn chars(&self) -> usize {
        self.text().chars().count()
    }

    fn push_undo(&mut self) {
        self.undo.push(self.text());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
}

#[derive(Debug)]
pub struct StickyState {
    pub id: window::Id,
    pub note_id: String,
    pub editor: EditorState,
    pub always_on_top: bool,
    pub opacity: f32,
    pub hidden: bool,
    pub dirty_since: Option<std::time::Instant>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DialogKind {
    ConfirmDelete { note_id: String, permanent: bool },
    EmptyTrash,
    NewFolder,
    RenameFolder { id: String },
    NewTag,
    RenameTag { id: String },
    ManageFolder { id: String, color: String },
    ManageTag { id: String, color: String },
    SetRepository,
    RestoreBackup { file: String },
    ResetSettings,
    Alert { title: String, body: String },
    Shortcut { action: String },
}

#[derive(Debug, Clone)]
pub struct DialogState {
    pub kind: DialogKind,
    pub value: String,
    pub secondary: String,
    pub error: Option<String>,
}

impl DialogState {
    pub fn new(kind: DialogKind) -> Self {
        let secondary = match &kind {
            DialogKind::ManageFolder { color, .. }
            | DialogKind::ManageTag { color, .. } => color.clone(),
            _ => String::new(),
        };
        Self {
            kind,
            value: String::new(),
            secondary,
            error: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum SettingChange {
    Theme(ThemeMode),
    Accent(String),
    FontFamily(String),
    FontSize(u16),
    EditorFont(String),
    EditorFontSize(u16),
    Scale(f32),
    WindowOpacity(f32),
    Autosave(u64),
    DefaultTitle(String),
    DefaultColor(String),
    WordWrap(bool),
    ShowWords(bool),
    ShowChars(bool),
    MarkdownPreview(bool),
    LineSpacing(f32),
    Compact(bool),
    Animations(bool),
    HighContrast(bool),
    LaunchStartup(bool),
    MinimizeTray(bool),
    RestoreNotes(bool),
    ConfirmDelete(bool),
    Language(String),
    AutoBackups(bool),
    BackupInterval(u64),
    BackupLocation(String),
    Repository(String),
}

#[derive(Debug, Clone)]
pub enum Message {
    Noop,
    DismissToast,
    CloseLatest(Option<window::Id>),
    MainWindowReady(Option<window::Id>),
    WindowOpened(window::Id),
    WindowResized(window::Id, Size),
    WindowPosition(window::Id, Option<Point>),
    CloseRequested(window::Id),
    WindowClosed(window::Id),
    Navigate(Navigation),
    ToggleSidebar,
    SidebarWidth(i32),
    ListWidth(i32),
    Search(String),
    Sort(SortMode),
    View(ViewMode),
    SelectNote(String),
    SelectAllMain,
    NewNote,
    NewSticky,
    Duplicate(String),
    TrashNote(String),
    ArchiveNote(String),
    RestoreNote(String),
    TogglePin(String),
    TitleEdited(String),
    ContentEdited(text_editor::Action),
    Undo,
    Redo,
    Bold,
    Italic,
    Checklist,
    ToggleFindReplace,
    FindChanged(String),
    ReplaceChanged(String),
    ReplaceAll,
    ColorChanged(String),
    TogglePreview,
    FolderPicked(Option<String>),
    TagToggled(String),
    SaveNow,
    SaveFinished(std::result::Result<(), String>),
    AutosaveTick,
    OpenSticky(String),
    StickyTitle(String, String),
    StickyContent(String, text_editor::Action),
    StickyUndo(String),
    StickyRedo(String),
    StickyFormat(String, FormatAction),
    StickyColor(String, String),
    StickyPreview(String),
    StickyOnTop(String),
    StickySave(String),
    StickyClose(String),
    HideAllSticky,
    ShowAllSticky,
    ContextNote(Option<String>),
    OpenDialog(DialogKind),
    DialogValue(String),
    DialogColor(String),
    FolderColor(String, String),
    TagColor(String, String),
    DeleteFolder(String),
    DeleteTag(String),
    DialogConfirm,
    DialogCancel,
    Setting(SettingChange),
    ResetSettings,
    ImportFiles,
    ImportResult(std::result::Result<Vec<Note>, String>),
    ExportAll,
    ExportSelected,
    BackupNow,
    RestoreBackupDialog,
    BackupResult(std::result::Result<BackupInfo, String>),
    RestoreResult(std::result::Result<(), String>),
    OpenDataFolder,
    EmptyTrash,
    CheckUpdates,
    UpdateResult(std::result::Result<Option<ReleaseInfo>, String>),
    LinkClicked(String),
    TrayTick,
    TrayMenu(String),
    KeyPressed(
        iced::keyboard::Key,
        iced::keyboard::key::Physical,
        iced::keyboard::Modifiers,
    ),
    SystemThemeChanged(bool),
    NoteCreated(std::result::Result<String, String>),
    StickyCreated(std::result::Result<String, String>),
    NoteDuplicated(std::result::Result<Option<Note>, String>),
    NoteChanged(std::result::Result<(), String>),
    NotesImported(usize),
    NotesExported(std::result::Result<String, String>),
    NotesTrashed(std::result::Result<(), String>),
    NotesEmptied(std::result::Result<usize, String>),
}

/// The complete application state.
pub struct AppState {
    pub database: Arc<Database>,
    pub config: Config,
    pub navigation: Navigation,
    pub notes: Vec<Note>,
    pub folders: Vec<Folder>,
    pub tags: Vec<Tag>,
    pub search: String,
    pub sort: SortMode,
    pub view: ViewMode,
    pub editor: EditorState,
    pub autosave: Autosave,
    pub sticky: HashMap<String, StickyState>,
    pub sticky_by_window: HashMap<window::Id, String>,
    pub main_window: Option<window::Id>,
    pub sidebar_width: u16,
    pub list_width: u16,
    pub sidebar_collapsed: bool,
    pub selected: Vec<String>,
    pub context_note: Option<String>,
    pub dialog: Option<DialogState>,
    pub toast: Option<String>,
    pub system_dark: bool,
    pub backups: Vec<BackupInfo>,
    pub update_status: Option<String>,
    pub tray_rx: Option<std::sync::mpsc::Receiver<String>>,
    /// Parsed Markdown for the preview, owned by state so views never borrow
    /// from a local variable.
    pub preview_items: Vec<iced::widget::markdown::Item>,
}

impl AppState {
    pub fn theme(&self) -> softfern_core::ui::theme::Theme {
        crate::themes::theme(&self.config, self.system_dark)
    }

    pub fn iced_theme(&self) -> iced::Theme {
        self.theme().iced_theme()
    }

    fn refresh(&mut self) {
        let database = &self.database;
        let navigation = self.navigation.clone();
        let search = self.search.clone();
        let sort = self.sort;
        let result = database.with(|conn| {
            let mut notes = match &navigation {
                Navigation::Archive | Navigation::Trash => {
                    repository::list_notes(conn, true)?
                }
                _ => {
                    if search.trim().is_empty() {
                        repository::list_notes(conn, false)?
                    } else {
                        repository::search_notes(conn, &search)?
                    }
                }
            };
            notes.retain(|note| match &navigation {
                Navigation::All => !note.archived && !note.deleted,
                Navigation::Recent => {
                    !note.archived
                        && !note.deleted
                        && crate::utils::days_since(note.updated_at) <= 7
                }
                Navigation::Pinned => note.pinned && !note.archived && !note.deleted,
                Navigation::Folder(id) => {
                    note.folder_id.as_deref() == Some(id.as_str()) && !note.deleted
                }
                Navigation::Tag(id) => {
                    note.tags.iter().any(|tag| tag.as_str() == id.as_str())
                        && !note.deleted
                }
                Navigation::Archive => note.archived && !note.deleted,
                Navigation::Trash => note.deleted,
                Navigation::Settings | Navigation::About => false,
            });
            match sort {
                SortMode::Modified => {
                    notes.sort_by_key(|note| std::cmp::Reverse(note.updated_at))
                }
                SortMode::Created => {
                    notes.sort_by_key(|note| std::cmp::Reverse(note.created_at))
                }
                SortMode::Title => notes.sort_by_key(|note| note.title.to_lowercase()),
            }
            let folders = repository::list_folders(conn)?;
            let tags = repository::list_tags(conn)?;
            Ok((notes, folders, tags))
        });
        match result {
            Ok((notes, folders, tags)) => {
                self.notes = notes;
                self.folders = folders;
                self.tags = tags;
            }
            Err(error) => {
                error!("Could not refresh notes: {error}");
                self.toast = Some(error.to_string());
            }
        }
    }

    pub fn note(&self, id: &str) -> Option<&Note> {
        self.notes.iter().find(|note| note.id == id)
    }

    fn load_note(&mut self, id: &str) {
        let db = Arc::clone(&self.database);
        let default_color = self.config.general.default_color.clone();
        let result = db.with(|conn| repository::get_note(conn, id));
        match result {
            Ok(Some(note)) => {
                self.editor = EditorState::new(Some(&note), &default_color);
                self.autosave = Autosave::new(self.config.general.autosave_ms);
                self.selected.clear();
                self.selected.push(id.to_owned());
                self.preview_items =
                    iced::widget::markdown::parse(&self.editor.text()).collect();
            }
            Ok(None) => self.toast = Some("Note no longer exists".to_owned()),
            Err(error) => {
                error!("Could not load note: {error}");
                self.toast = Some(error.to_string());
            }
        }
    }

    fn persist_config(&mut self) {
        if let Err(error) = self.config.save() {
            error!("Could not save settings: {error}");
            self.toast = Some(error.to_string());
        }
    }
}

/// Creates the initial state. Synchronous setup is kept intentionally small.
pub fn boot() -> (AppState, Task<Message>) {
    let config = Config::load();
    let database_path = crate::database_path()
        .unwrap_or_else(|_| std::path::PathBuf::from("softfern-notes.db"));
    let database = match Database::open(database_path) {
        Ok(database) => Arc::new(database),
        Err(error) => {
            error!("Database could not be opened: {error}");
            // Fall back to an in-memory database so the UI can display a
            // readable error instead of crashing.
            Arc::new(Database::in_memory().expect("in-memory database"))
        }
    };

    let mut state = AppState {
        database,
        config,
        navigation: Navigation::All,
        notes: Vec::new(),
        folders: Vec::new(),
        tags: Vec::new(),
        search: String::new(),
        sort: SortMode::Modified,
        view: ViewMode::List,
        editor: EditorState::new(None, "#F1F5EC"),
        autosave: Autosave::new(800),
        sticky: HashMap::new(),
        sticky_by_window: HashMap::new(),
        main_window: None,
        sidebar_width: 210,
        list_width: 280,
        sidebar_collapsed: false,
        selected: Vec::new(),
        context_note: None,
        dialog: None,
        toast: None,
        system_dark: false,
        backups: Vec::new(),
        update_status: None,
        tray_rx: None,
        preview_items: Vec::new(),
    };
    state.refresh();

    // Restore previously open sticky notes when requested.
    let mut tasks = vec![window::oldest().map(Message::MainWindowReady)];

    if state.config.general.restore_open_notes {
        let ids = state
            .database
            .with(repository::open_window_ids)
            .unwrap_or_default();
        for id in ids {
            tasks.push(open_sticky_task(&mut state, &id, true));
        }
    }
    let backups = state
        .database
        .with(|conn| repository::get_setting::<Vec<BackupInfo>>(conn, "backups"))
        .unwrap_or(None)
        .unwrap_or_default();
    state.backups = backups;

    let rx = crate::tray::start();
    state.tray_rx = rx;

    (state, Task::batch(tasks))
}

fn open_sticky_task(
    state: &mut AppState,
    note_id: &str,
    restoring: bool,
) -> Task<Message> {
    let note = state
        .database
        .with(|conn| repository::get_note(conn, note_id))
        .ok()
        .flatten();
    let Some(note) = note else {
        return Task::none();
    };
    let window_state = state
        .database
        .with(|conn| repository::get_window_state(conn, note_id))
        .ok()
        .flatten();
    let settings = sticky_window::settings(&state.config, &note, window_state.as_ref());
    let (id, task) = window::open(settings);

    let editor = EditorState::new(Some(&note), &state.config.general.default_color);
    let on_top = note.always_on_top
        || window_state
            .as_ref()
            .is_some_and(|state| state.always_on_top);
    let opacity = if crate::platform::opacity_supported() {
        window_state
            .as_ref()
            .map(|state| state.opacity)
            .unwrap_or(note.opacity)
    } else {
        1.0
    };
    state.sticky.insert(
        note_id.to_owned(),
        StickyState {
            id,
            note_id: note_id.to_owned(),
            editor,
            always_on_top: on_top,
            opacity,
            hidden: false,
            dirty_since: None,
        },
    );
    state.sticky_by_window.insert(id, note_id.to_owned());
    if restoring {
        info!("Restored sticky window for note {note_id}");
    }
    let level = if on_top {
        window::Level::AlwaysOnTop
    } else {
        window::Level::Normal
    };
    Task::batch([
        window::set_level(id, level),
        task.map(move |_| Message::WindowOpened(id)),
    ])
}

// ---------------------------------------------------------------------------
// Update
// ---------------------------------------------------------------------------

pub fn update(state: &mut AppState, message: Message) -> Task<Message> {
    if !matches!(
        message,
        Message::ContextNote(_)
            | Message::DialogValue(_)
            | Message::DialogColor(_)
            | Message::AutosaveTick
            | Message::TrayTick
            | Message::WindowResized(_, _)
            | Message::WindowPosition(_, _)
            | Message::SystemThemeChanged(_)
    ) {
        state.context_note = None;
    }
    match message {
        Message::Noop => Task::none(),
        Message::DismissToast => {
            state.toast = None;
            state.update_status = None;
            Task::none()
        }
        Message::CloseLatest(id) => {
            let id = id.or(state.main_window);
            match id {
                Some(id) => update(state, Message::CloseRequested(id)),
                None => Task::none(),
            }
        }
        Message::MainWindowReady(id) => {
            state.main_window = id;
            Task::none()
        }
        Message::WindowOpened(id) => {
            // The sticky entry is created before the task completes; this
            // message only makes sure the window is registered.
            if let Some(sticky) = state
                .sticky_by_window
                .get(&id)
                .and_then(|note_id| state.sticky.get_mut(note_id))
            {
                sticky.id = id;
            }
            Task::none()
        }
        Message::WindowResized(id, size) => {
            if let Some(note_id) = state.sticky_by_window.get(&id).cloned() {
                persist_window(state, &note_id, Some(size), None);
            }
            Task::none()
        }
        Message::WindowPosition(id, point) => {
            if let Some(note_id) = state.sticky_by_window.get(&id).cloned() {
                persist_window(state, &note_id, None, point);
            }
            Task::none()
        }
        Message::CloseRequested(id) => {
            if state.main_window == Some(id) {
                if state.config.general.minimize_to_tray
                    && crate::platform::tray_supported()
                {
                    Task::batch([flush_all(state), window::minimize(id, true)])
                } else {
                    flush_all(state)
                }
            } else {
                let note_id = state.sticky_by_window.get(&id).cloned();
                if let Some(note_id) = note_id {
                    let save = save_sticky(state, &note_id);
                    if let Some(sticky) = state.sticky.get_mut(&note_id) {
                        sticky.hidden = true;
                    }
                    persist_open(state, &note_id, false);
                    return Task::batch([save, window::close(id)]);
                }
                window::close(id)
            }
        }
        Message::WindowClosed(id) => {
            if let Some(note_id) = state.sticky_by_window.remove(&id) {
                state.sticky.remove(&note_id);
            }
            Task::none()
        }
        Message::Navigate(navigation) => {
            state.navigation = navigation;
            state.context_note = None;
            state.refresh();
            Task::none()
        }
        Message::ToggleSidebar => {
            state.sidebar_collapsed = !state.sidebar_collapsed;
            Task::none()
        }
        Message::SidebarWidth(delta) => {
            state.sidebar_width = state
                .sidebar_width
                .saturating_add_signed(delta as i16)
                .clamp(150, 360);
            Task::none()
        }
        Message::ListWidth(delta) => {
            state.list_width = state
                .list_width
                .saturating_add_signed(delta as i16)
                .clamp(200, 480);
            Task::none()
        }
        Message::Search(value) => {
            state.search = value;
            state.refresh();
            Task::none()
        }
        Message::Sort(sort) => {
            state.sort = sort;
            state.refresh();
            Task::none()
        }
        Message::View(view) => {
            state.view = view;
            Task::none()
        }
        Message::SelectNote(id) => {
            state.load_note(&id);
            Task::none()
        }
        Message::SelectAllMain => {
            state.editor.content.perform(text_editor::Action::SelectAll);
            Task::none()
        }
        Message::NewNote => {
            let color = state.config.general.default_color.clone();
            let title = state.config.general.default_title.clone();
            let note = Note::new(title, "", color);
            let db = Arc::clone(&state.database);
            let id = note.id.clone();
            Task::perform(
                async move { db.with(|conn| repository::save_note(conn, &note)) },
                move |result| {
                    Message::NoteCreated(
                        result.map(|()| id.clone()).map_err(|e| e.to_string()),
                    )
                },
            )
        }
        Message::NewSticky => {
            let color = state.config.general.default_color.clone();
            let title = state.config.general.default_title.clone();
            let mut note = Note::new(title, "", color);
            note.always_on_top = false;
            let db = Arc::clone(&state.database);
            let id = note.id.clone();
            Task::perform(
                async move { db.with(|conn| repository::save_note(conn, &note)) },
                move |result| {
                    Message::StickyCreated(
                        result.map(|()| id.clone()).map_err(|e| e.to_string()),
                    )
                },
            )
        }
        Message::Duplicate(id) => {
            let db = Arc::clone(&state.database);
            Task::perform(
                async move { db.with(|conn| repository::duplicate_note(conn, &id)) },
                |result| Message::NoteDuplicated(result.map_err(|e| e.to_string())),
            )
        }
        Message::TrashNote(id) => {
            if state.config.general.confirm_delete {
                state.dialog = Some(DialogState::new(DialogKind::ConfirmDelete {
                    note_id: id,
                    permanent: false,
                }));
                Task::none()
            } else {
                trash_note_task(state, &id, false)
            }
        }
        Message::ArchiveNote(id) => {
            let db = Arc::clone(&state.database);
            Task::perform(
                async move { db.with(|conn| set_archive(conn, &id, true)) },
                |result| Message::NoteChanged(result.map_err(|e| e.to_string())),
            )
        }
        Message::RestoreNote(id) => {
            let db = Arc::clone(&state.database);
            Task::perform(
                async move { db.with(|conn| repository::restore_note(conn, &id)) },
                |result| Message::NoteChanged(result.map_err(|e| e.to_string())),
            )
        }
        Message::TogglePin(id) => {
            let db = Arc::clone(&state.database);
            Task::perform(
                async move { db.with(|conn| toggle_pin(conn, &id)) },
                |result| Message::NoteChanged(result.map_err(|e| e.to_string())),
            )
        }
        Message::TitleEdited(title) => {
            state.editor.title = title;
            state.autosave.mark_edited();
            sync_preview(state);
            Task::none()
        }
        Message::ContentEdited(action) => {
            if matches!(action, text_editor::Action::Edit(_)) {
                state.editor.push_undo();
                state.autosave.mark_edited();
            }
            state.editor.content.perform(action);
            sync_preview(state);
            Task::none()
        }
        Message::Undo => {
            if let Some(previous) = state.editor.undo.pop() {
                let current = state.editor.text();
                state.editor.redo.push(current);
                state.editor.content = text_editor::Content::with_text(&previous);
                state.autosave.mark_edited();
                sync_preview(state);
            }
            Task::none()
        }
        Message::Redo => {
            if let Some(next) = state.editor.redo.pop() {
                let current = state.editor.text();
                state.editor.undo.push(current);
                state.editor.content = text_editor::Content::with_text(&next);
                state.autosave.mark_edited();
                sync_preview(state);
            }
            Task::none()
        }
        Message::Bold => format_selection(state, "**", "**"),
        Message::Italic => format_selection(state, "*", "*"),
        Message::Checklist => format_line(state, "- [ ] "),
        Message::ToggleFindReplace => {
            state.editor.find_visible = !state.editor.find_visible;
            Task::none()
        }
        Message::FindChanged(value) => {
            state.editor.find = value;
            Task::none()
        }
        Message::ReplaceChanged(value) => {
            state.editor.replace = value;
            Task::none()
        }
        Message::ReplaceAll => {
            let (text, count) = crate::utils::replace_all(
                &state.editor.text(),
                &state.editor.find,
                &state.editor.replace,
            );
            if count > 0 {
                state.editor.push_undo();
                state.editor.content = text_editor::Content::with_text(&text);
                state.autosave.mark_edited();
                sync_preview(state);
                state.toast = Some(format!("Replaced {count} occurrence(s)"));
            }
            Task::none()
        }
        Message::ColorChanged(color) => {
            state.editor.color = color;
            state.autosave.mark_edited();
            Task::none()
        }
        Message::TogglePreview => {
            state.editor.preview = !state.editor.preview;
            Task::none()
        }
        Message::FolderPicked(folder_id) => {
            if let Some(note_id) = state.editor.note_id.clone() {
                let db = Arc::clone(&state.database);
                return Task::perform(
                    async move {
                        db.with(|conn| set_folder(conn, &note_id, folder_id.as_deref()))
                    },
                    |result| Message::NoteChanged(result.map_err(|e| e.to_string())),
                );
            }
            Task::none()
        }
        Message::TagToggled(tag_id) => {
            if let Some(note_id) = state.editor.note_id.clone() {
                let db = Arc::clone(&state.database);
                return Task::perform(
                    async move { db.with(|conn| toggle_tag(conn, &note_id, &tag_id)) },
                    |result| Message::NoteChanged(result.map_err(|e| e.to_string())),
                );
            }
            Task::none()
        }
        Message::SaveNow => {
            let mut tasks = vec![save_editor(state)];
            for note_id in state.sticky.keys().cloned().collect::<Vec<_>>() {
                if let Some(sticky) = state.sticky.get_mut(&note_id) {
                    sticky.dirty_since = None;
                }
                tasks.push(save_sticky(state, &note_id));
            }
            Task::batch(tasks)
        }
        Message::SaveFinished(result) => {
            match result {
                Ok(()) => {
                    state.autosave.mark_saved();
                    state.refresh();
                }
                Err(error) => {
                    error!("Save failed: {error}");
                    state.autosave.mark_error(error.clone());
                    state.toast = Some(error);
                }
            }
            Task::none()
        }
        Message::AutosaveTick => {
            let now = Instant::now();
            let interval = Duration::from_millis(state.config.general.autosave_ms);
            let mut tasks = Vec::new();
            if state.autosave.should_save(now) && state.autosave.is_dirty() {
                state.autosave.mark_saving();
                tasks.push(save_editor(state));
            }
            let due: Vec<String> = state
                .sticky
                .iter()
                .filter(|(_, sticky)| {
                    sticky
                        .dirty_since
                        .is_some_and(|since| now.duration_since(since) >= interval)
                })
                .map(|(id, _)| id.clone())
                .collect();
            for note_id in due {
                if let Some(sticky) = state.sticky.get_mut(&note_id) {
                    sticky.dirty_since = None;
                }
                tasks.push(save_sticky(state, &note_id));
            }
            Task::batch(tasks)
        }
        Message::OpenSticky(id) => {
            if state.sticky.contains_key(&id) {
                if let Some(sticky) = state.sticky.get_mut(&id) {
                    sticky.hidden = false;
                }
                let window_id = state.sticky.get(&id).map(|sticky| sticky.id);
                if let Some(window_id) = window_id {
                    return Task::batch([
                        window::gain_focus(window_id),
                        window::minimize(window_id, false),
                    ]);
                }
                Task::none()
            } else {
                open_sticky_task(state, &id, false)
            }
        }
        Message::StickyTitle(note_id, title) => {
            if let Some(sticky) = state.sticky.get_mut(&note_id) {
                sticky.editor.title = title;
                sticky.editor.push_undo();
                sticky.dirty_since = Some(Instant::now());
            }
            Task::none()
        }
        Message::StickyContent(note_id, action) => {
            if let Some(sticky) = state.sticky.get_mut(&note_id) {
                if matches!(action, text_editor::Action::Edit(_)) {
                    sticky.editor.push_undo();
                }
                sticky.editor.content.perform(action);
                sticky.dirty_since = Some(Instant::now());
            }
            Task::none()
        }
        Message::StickyUndo(note_id) => {
            let previous = state
                .sticky
                .get_mut(&note_id)
                .and_then(|sticky| sticky.editor.undo.pop());
            if let (Some(previous), Some(sticky)) =
                (previous, state.sticky.get_mut(&note_id))
            {
                let current = sticky.editor.text();
                sticky.editor.redo.push(current);
                sticky.editor.content = text_editor::Content::with_text(&previous);
                sticky.dirty_since = Some(Instant::now());
            }
            Task::none()
        }
        Message::StickyRedo(note_id) => {
            let next = state
                .sticky
                .get_mut(&note_id)
                .and_then(|sticky| sticky.editor.redo.pop());
            if let (Some(next), Some(sticky)) = (next, state.sticky.get_mut(&note_id)) {
                let current = sticky.editor.text();
                sticky.editor.undo.push(current);
                sticky.editor.content = text_editor::Content::with_text(&next);
                sticky.dirty_since = Some(Instant::now());
            }
            Task::none()
        }
        Message::StickyFormat(note_id, action) => {
            if let Some(sticky) = state.sticky.get_mut(&note_id) {
                match action {
                    FormatAction::Undo => {
                        if let Some(previous) = sticky.editor.undo.pop() {
                            let current = sticky.editor.text();
                            sticky.editor.redo.push(current);
                            sticky.editor.content =
                                text_editor::Content::with_text(&previous);
                        }
                    }
                    FormatAction::Redo => {
                        if let Some(next) = sticky.editor.redo.pop() {
                            let current = sticky.editor.text();
                            sticky.editor.undo.push(current);
                            sticky.editor.content =
                                text_editor::Content::with_text(&next);
                        }
                    }
                    FormatAction::SelectAll => {
                        sticky
                            .editor
                            .content
                            .perform(text_editor::Action::SelectAll);
                    }
                    FormatAction::Bold
                    | FormatAction::Italic
                    | FormatAction::Checklist => {
                        let marker = match action {
                            FormatAction::Bold => ("**", "**"),
                            FormatAction::Italic => ("*", "*"),
                            _ => ("", ""),
                        };
                        if matches!(action, FormatAction::Checklist) {
                            let current = sticky.editor.text();
                            let updated = current
                                .lines()
                                .map(|line| format!("- [ ] {line}"))
                                .collect::<Vec<_>>()
                                .join("\n");
                            sticky.editor.push_undo();
                            sticky.editor.content =
                                text_editor::Content::with_text(&updated);
                        } else if let Some(selected) = sticky
                            .editor
                            .content
                            .selection()
                            .filter(|selection| !selection.is_empty())
                        {
                            let current = sticky.editor.text();
                            if let Some(start) = current.find(&selected) {
                                let mut updated = String::new();
                                updated.push_str(&current[..start]);
                                updated.push_str(&format!(
                                    "{}{}{}",
                                    marker.0, selected, marker.1
                                ));
                                updated.push_str(&current[start + selected.len()..]);
                                sticky.editor.push_undo();
                                sticky.editor.content =
                                    text_editor::Content::with_text(&updated);
                            }
                        }
                    }
                }
                sticky.dirty_since = Some(Instant::now());
            }
            Task::none()
        }
        Message::StickyColor(note_id, color) => {
            if let Some(sticky) = state.sticky.get_mut(&note_id) {
                sticky.editor.color = color;
                sticky.dirty_since = Some(Instant::now());
            }
            Task::none()
        }
        Message::StickyPreview(note_id) => {
            if let Some(sticky) = state.sticky.get_mut(&note_id) {
                sticky.editor.preview = !sticky.editor.preview;
            }
            Task::none()
        }
        Message::StickyOnTop(note_id) => {
            let on_top = if let Some(sticky) = state.sticky.get_mut(&note_id) {
                sticky.always_on_top = !sticky.always_on_top;
                sticky.always_on_top
            } else {
                false
            };
            let window_id = state.sticky.get(&note_id).map(|sticky| sticky.id);
            persist_open(state, &note_id, true);
            if let Some(window_id) = window_id {
                window::set_level(
                    window_id,
                    if on_top {
                        window::Level::AlwaysOnTop
                    } else {
                        window::Level::Normal
                    },
                )
            } else {
                Task::none()
            }
        }
        Message::StickySave(note_id) => {
            if let Some(sticky) = state.sticky.get_mut(&note_id) {
                sticky.dirty_since = None;
            }
            save_sticky(state, &note_id)
        }
        Message::StickyClose(note_id) => {
            let window_id = state.sticky.get(&note_id).map(|sticky| sticky.id);
            if let Some(sticky) = state.sticky.get_mut(&note_id) {
                sticky.hidden = true;
            }
            persist_open(state, &note_id, false);
            let task = save_sticky(state, &note_id);
            if let Some(window_id) = window_id {
                Task::batch([task, window::close(window_id)])
            } else {
                task
            }
        }
        Message::HideAllSticky => {
            for sticky in state.sticky.values_mut() {
                sticky.hidden = true;
            }
            Task::batch(
                state
                    .sticky
                    .values()
                    .map(|sticky| window::minimize(sticky.id, true))
                    .collect::<Vec<_>>(),
            )
        }
        Message::ShowAllSticky => {
            for sticky in state.sticky.values_mut() {
                sticky.hidden = false;
            }
            Task::batch(
                state
                    .sticky
                    .values()
                    .map(|sticky| window::minimize(sticky.id, false))
                    .collect::<Vec<_>>(),
            )
        }
        Message::ContextNote(id) => {
            state.context_note = id;
            Task::none()
        }
        Message::OpenDialog(kind) => {
            state.dialog = Some(DialogState::new(kind));
            Task::none()
        }
        Message::DialogValue(value) => {
            if let Some(dialog) = state.dialog.as_mut() {
                dialog.value = value;
                dialog.error = None;
            }
            Task::none()
        }
        Message::DialogColor(value) => {
            if let Some(dialog) = state.dialog.as_mut() {
                dialog.secondary = value;
            }
            Task::none()
        }
        Message::FolderColor(id, color) => {
            let color = if crate::config::is_hex_color(&color) {
                color
            } else {
                "#E7EFE2".to_owned()
            };
            let db = Arc::clone(&state.database);
            Task::perform(
                async move {
                    db.with(|conn| {
                        let mut folder = repository::list_folders(conn)?
                            .into_iter()
                            .find(|folder| folder.id == id)
                            .ok_or_else(|| {
                                SoftfernError::Database("Folder missing".to_owned())
                            })?;
                        folder.color = color;
                        repository::save_folder(conn, &folder)
                    })
                },
                |result| Message::NoteChanged(result.map_err(|error| error.to_string())),
            )
        }
        Message::TagColor(id, color) => {
            let color = if crate::config::is_hex_color(&color) {
                color
            } else {
                "#DCEBD9".to_owned()
            };
            let db = Arc::clone(&state.database);
            Task::perform(
                async move {
                    db.with(|conn| {
                        let mut tag = repository::list_tags(conn)?
                            .into_iter()
                            .find(|tag| tag.id == id)
                            .ok_or_else(|| {
                                SoftfernError::Database("Tag missing".to_owned())
                            })?;
                        tag.color = color;
                        repository::save_tag(conn, &tag)
                    })
                },
                |result| Message::NoteChanged(result.map_err(|error| error.to_string())),
            )
        }
        Message::DeleteFolder(id) => {
            state.dialog = None;
            let db = Arc::clone(&state.database);
            Task::perform(
                async move { db.with(|conn| repository::delete_folder(conn, &id)) },
                |result| Message::NoteChanged(result.map_err(|error| error.to_string())),
            )
        }
        Message::DeleteTag(id) => {
            state.dialog = None;
            let db = Arc::clone(&state.database);
            Task::perform(
                async move { db.with(|conn| repository::delete_tag(conn, &id)) },
                |result| Message::NoteChanged(result.map_err(|error| error.to_string())),
            )
        }
        Message::DialogCancel => {
            state.dialog = None;
            Task::none()
        }
        Message::DialogConfirm => handle_dialog(state),
        Message::Setting(change) => apply_setting(state, change),
        Message::ResetSettings => {
            state.config = Config::reset();
            state.persist_config();
            state.dialog = None;
            state.toast = Some("Settings restored to defaults".to_owned());
            match crate::platform::set_startup(state.config.general.launch_on_startup) {
                Ok(()) => {}
                Err(error) => warn!("Startup registration: {error}"),
            }
            Task::none()
        }
        Message::ImportFiles => Task::perform(import_pick(), |result| {
            Message::ImportResult(result.map_err(|error| error.to_string()))
        }),
        Message::ImportResult(result) => match result {
            Ok(notes) => {
                let db = Arc::clone(&state.database);
                let count = notes.len();
                Task::perform(
                    async move {
                        db.with(|conn| {
                            for note in &notes {
                                repository::save_note(conn, note)?;
                            }
                            Ok(())
                        })
                    },
                    move |result| match result {
                        Ok(()) => Message::NotesImported(count),
                        Err(error) => Message::ImportResult(Err(error.to_string())),
                    },
                )
            }
            Err(error) => {
                state.toast = Some(error.clone());
                Task::none()
            }
        },
        Message::ExportAll => export_task(state, None),
        Message::ExportSelected => export_task(state, Some(state.selected.clone())),
        Message::BackupNow => {
            let db_path = state.database.path().to_path_buf();
            let backup_dir = crate::backup_dir().unwrap_or_default();
            Task::perform(
                async move {
                    crate::services::backup::create_backup(
                        &db_path,
                        &backup_dir,
                        "manual",
                    )
                },
                |result| Message::BackupResult(result.map_err(|error| error.to_string())),
            )
        }
        Message::RestoreBackupDialog => {
            let backup_dir = crate::backup_dir().unwrap_or_default();
            let backups =
                crate::services::backup::list_backups(&backup_dir).unwrap_or_default();
            if backups.is_empty() {
                state.toast = Some("No backups found".to_owned());
                Task::none()
            } else {
                state.backups = backups.clone();
                state.dialog = Some(DialogState::new(DialogKind::RestoreBackup {
                    file: backups[0].file.clone(),
                }));
                Task::none()
            }
        }
        Message::BackupResult(result) => match result {
            Ok(info) => {
                state.backups.insert(0, info.clone());
                if state.config.data.last_backup.is_none() {
                    state.config.data.last_backup = Some(info.created_at.to_string());
                }
                state.persist_config();
                state.toast = Some(format!("Backup created: {}", info.file));
                Task::none()
            }
            Err(error) => {
                state.toast = Some(error.clone());
                Task::none()
            }
        },
        Message::RestoreResult(result) => {
            state.refresh();
            state.toast = Some(match result {
                Ok(()) => "Backup restored successfully".to_owned(),
                Err(error) => error,
            });
            Task::none()
        }
        Message::OpenDataFolder => {
            let dir = crate::data_dir().unwrap_or_default();
            match crate::platform::open_folder(&dir) {
                Ok(()) => {}
                Err(error) => state.toast = Some(error.to_string()),
            }
            Task::none()
        }
        Message::EmptyTrash => {
            if state.config.general.confirm_delete {
                state.dialog = Some(DialogState::new(DialogKind::EmptyTrash));
                Task::none()
            } else {
                empty_trash(state)
            }
        }
        Message::CheckUpdates => {
            let url = crate::config::repository_url(&state.config).unwrap_or_default();
            state.update_status = Some("Checking for updates…".to_owned());
            Task::perform(
                async move { crate::services::updates::check(&url, crate::APP_VERSION) },
                |result| Message::UpdateResult(result.map_err(|error| error.to_string())),
            )
        }
        Message::UpdateResult(result) => {
            state.update_status = Some(match result {
                Ok(Some(release)) => format!("Version {} is available", release.version),
                Ok(None) => "You are up to date".to_owned(),
                Err(error) => error,
            });
            state.toast = state.update_status.clone();
            Task::none()
        }
        Message::LinkClicked(url) => {
            if let Err(error) = crate::platform::open_url(&url) {
                state.toast = Some(error.to_string());
            }
            Task::none()
        }
        Message::TrayTick => {
            let mut actions = Vec::new();
            if let Some(rx) = state.tray_rx.as_ref() {
                while let Ok(action) = rx.try_recv() {
                    actions.push(action);
                }
            }
            Task::batch(
                actions
                    .into_iter()
                    .map(|action| update(state, Message::TrayMenu(action))),
            )
        }
        Message::TrayMenu(action) => handle_tray(state, &action),
        Message::KeyPressed(key, physical, modifiers) => {
            match crate::shortcuts::action_for_event(
                &state.config.shortcuts,
                &key,
                physical,
                modifiers,
            ) {
                Some(ShortcutAction::NewNote) => update(state, Message::NewNote),
                Some(ShortcutAction::NewSticky) => update(state, Message::NewSticky),
                Some(ShortcutAction::Save) => update(state, Message::SaveNow),
                Some(ShortcutAction::Search) => {
                    state.navigation = Navigation::All;
                    state.refresh();
                    iced::widget::operation::focus::<Message>("search")
                }
                Some(ShortcutAction::FindReplace) => {
                    update(state, Message::ToggleFindReplace)
                }
                Some(ShortcutAction::Undo) => update(state, Message::Undo),
                Some(ShortcutAction::Redo) => update(state, Message::Redo),
                Some(ShortcutAction::SelectAll) => {
                    state.editor.content.perform(text_editor::Action::SelectAll);
                    Task::none()
                }
                Some(ShortcutAction::Bold) => update(state, Message::Bold),
                Some(ShortcutAction::Italic) => update(state, Message::Italic),
                Some(ShortcutAction::ToggleOnTop) => {
                    let note_id = state
                        .editor
                        .note_id
                        .clone()
                        .or_else(|| state.sticky.keys().next().cloned());
                    match note_id {
                        Some(id) => update(state, Message::StickyOnTop(id)),
                        None => {
                            state.toast = Some(
                                "Open a sticky note to toggle always-on-top".to_owned(),
                            );
                            Task::none()
                        }
                    }
                }
                Some(ShortcutAction::CloseWindow) => {
                    window::latest().map(Message::CloseLatest)
                }
                Some(ShortcutAction::Settings) => {
                    update(state, Message::Navigate(Navigation::Settings))
                }
                Some(ShortcutAction::Quit) => {
                    let task = flush_all(state);
                    Task::batch([task, iced::exit()])
                }
                Some(ShortcutAction::Escape) => {
                    state.dialog = None;
                    state.context_note = None;
                    state.editor.find_visible = false;
                    Task::none()
                }
                None => Task::none(),
            }
        }
        Message::SystemThemeChanged(dark) => {
            state.system_dark = dark;
            Task::none()
        }
        // Internal messages used by tasks:
        Message::NoteCreated(result) => match result {
            Ok(id) => {
                state.refresh();
                state.load_note(&id);
                Task::none()
            }
            Err(error) => {
                state.toast = Some(error);
                Task::none()
            }
        },
        Message::StickyCreated(result) => match result {
            Ok(id) => {
                state.refresh();
                open_sticky_task(state, &id, false)
            }
            Err(error) => {
                state.toast = Some(error);
                Task::none()
            }
        },
        Message::NoteDuplicated(result) => {
            state.refresh();
            match result {
                Ok(Some(note)) => state.load_note(&note.id),
                Ok(None) => state.toast = Some("Note no longer exists".to_owned()),
                Err(error) => state.toast = Some(error),
            }
            Task::none()
        }
        Message::NoteChanged(result) => {
            state.refresh();
            if let Err(error) = result {
                state.toast = Some(error);
            }
            Task::none()
        }
        Message::NotesImported(count) => {
            state.refresh();
            state.toast = Some(format!("Imported {count} note(s)"));
            Task::none()
        }
        Message::NotesExported(result) => {
            state.toast = Some(match result {
                Ok(path) => format!("Exported to {}", path),
                Err(error) => error,
            });
            Task::none()
        }
        Message::NotesTrashed(result) => {
            state.refresh();
            state.toast = Some(match result {
                Ok(()) => "Note moved to trash".to_owned(),
                Err(error) => error,
            });
            Task::none()
        }
        Message::NotesEmptied(result) => {
            state.refresh();
            state.toast = Some(match result {
                Ok(count) => format!("Permanently deleted {count} note(s)"),
                Err(error) => error,
            });
            Task::none()
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn set_archive(
    connection: &rusqlite::Connection,
    id: &str,
    archived: bool,
) -> Result<()> {
    let mut note = repository::get_note(connection, id)?
        .ok_or_else(|| SoftfernError::Database("Note no longer exists".to_owned()))?;
    note.archived = archived;
    note.deleted = false;
    note.touch();
    repository::save_note(connection, &note)
}

fn toggle_pin(connection: &rusqlite::Connection, id: &str) -> Result<()> {
    let mut note = repository::get_note(connection, id)?
        .ok_or_else(|| SoftfernError::Database("Note no longer exists".to_owned()))?;
    note.pinned = !note.pinned;
    note.touch();
    repository::save_note(connection, &note)
}

fn set_folder(
    connection: &rusqlite::Connection,
    id: &str,
    folder_id: Option<&str>,
) -> Result<()> {
    let mut note = repository::get_note(connection, id)?
        .ok_or_else(|| SoftfernError::Database("Note no longer exists".to_owned()))?;
    note.folder_id = folder_id.map(str::to_owned);
    note.touch();
    repository::save_note(connection, &note)
}

fn toggle_tag(connection: &rusqlite::Connection, id: &str, tag_id: &str) -> Result<()> {
    let mut note = repository::get_note(connection, id)?
        .ok_or_else(|| SoftfernError::Database("Note no longer exists".to_owned()))?;
    if let Some(position) = note.tags.iter().position(|tag| tag == tag_id) {
        note.tags.remove(position);
    } else {
        note.tags.push(tag_id.to_owned());
    }
    note.touch();
    repository::save_note(connection, &note)
}

fn trash_note_task(state: &AppState, id: &str, permanent: bool) -> Task<Message> {
    let db = Arc::clone(&state.database);
    let id = id.to_owned();
    Task::perform(
        async move {
            db.with(|conn| {
                if permanent {
                    repository::permanently_delete_note(conn, &id)
                } else {
                    repository::trash_note(conn, &id)
                }
            })
        },
        |result| Message::NotesTrashed(result.map_err(|error| error.to_string())),
    )
}

fn save_editor(state: &AppState) -> Task<Message> {
    let Some(id) = state.editor.note_id.clone() else {
        return Task::none();
    };
    let title = state.editor.title.clone();
    let content = state.editor.text();
    let color = state.editor.color.clone();
    let db = Arc::clone(&state.database);
    Task::perform(
        async move {
            db.with(|conn| {
                let mut note = repository::get_note(conn, &id)?.ok_or_else(|| {
                    SoftfernError::Database("Note no longer exists".to_owned())
                })?;
                note.title = title;
                note.content = content;
                note.color = color;
                note.touch();
                repository::save_note(conn, &note)
            })
        },
        |result| Message::SaveFinished(result.map_err(|error| error.to_string())),
    )
}

fn save_sticky(state: &AppState, note_id: &str) -> Task<Message> {
    let Some(sticky) = state.sticky.get(note_id) else {
        return Task::none();
    };
    let title = sticky.editor.title.clone();
    let content = sticky.editor.text();
    let color = sticky.editor.color.clone();
    let always_on_top = sticky.always_on_top;
    let opacity = sticky.opacity;
    let id = note_id.to_owned();
    let db = Arc::clone(&state.database);
    Task::perform(
        async move {
            db.with(|conn| {
                let mut note = repository::get_note(conn, &id)?.ok_or_else(|| {
                    SoftfernError::Database("Note no longer exists".to_owned())
                })?;
                note.title = title;
                note.content = content;
                note.color = color;
                note.always_on_top = always_on_top;
                note.opacity = opacity;
                note.touch();
                repository::save_note(conn, &note)
            })
        },
        |result| Message::NoteChanged(result.map_err(|error| error.to_string())),
    )
}

fn persist_window(
    state: &AppState,
    note_id: &str,
    size: Option<Size>,
    point: Option<Point>,
) {
    let db = Arc::clone(&state.database);
    let note_id = note_id.to_owned();
    let sticky = state.sticky.get(&note_id);
    let (on_top, opacity) = sticky
        .map(|sticky| (sticky.always_on_top, sticky.opacity))
        .unwrap_or((false, 1.0));
    let _ = std::thread::spawn(move || {
        db.with(|conn| {
            let mut note = repository::get_note(conn, &note_id)?
                .ok_or_else(|| SoftfernError::Database("Note missing".to_owned()))?;
            if let Some(size) = size {
                note.width = Some(size.width);
                note.height = Some(size.height);
            }
            if let Some(point) = point {
                note.x = Some(point.x);
                note.y = Some(point.y);
            }
            repository::save_note(conn, &note)?;
            repository::save_window_state(
                conn,
                &note_id,
                &WindowState {
                    open: true,
                    x: note.x,
                    y: note.y,
                    width: note.width,
                    height: note.height,
                    always_on_top: on_top,
                    opacity,
                },
            )
        })
    });
}

fn persist_open(state: &AppState, note_id: &str, open: bool) {
    let db = Arc::clone(&state.database);
    let note_id = note_id.to_owned();
    let _ = std::thread::spawn(move || {
        db.with(|conn| {
            let note = repository::get_note(conn, &note_id)?;
            let current = repository::get_window_state(conn, &note_id)?;
            let defaults = WindowState {
                open,
                x: note.as_ref().and_then(|note| note.x),
                y: note.as_ref().and_then(|note| note.y),
                width: note.as_ref().and_then(|note| note.width),
                height: note.as_ref().and_then(|note| note.height),
                always_on_top: note.as_ref().is_some_and(|note| note.always_on_top),
                opacity: note.as_ref().map(|note| note.opacity).unwrap_or(1.0),
            };
            let state = current.unwrap_or(defaults);
            repository::save_window_state(conn, &note_id, &WindowState { open, ..state })
        })
    });
}

fn flush_all(state: &AppState) -> Task<Message> {
    let mut tasks = Vec::new();
    if state.autosave.is_dirty() {
        tasks.push(save_editor(state));
    }
    for note_id in state.sticky.keys() {
        tasks.push(save_sticky(state, note_id));
    }
    if let Err(error) = state.config.save() {
        error!("Could not save settings on exit: {error}");
    }
    Task::batch(tasks)
}

fn format_selection(state: &mut AppState, before: &str, after: &str) -> Task<Message> {
    let selected = state.editor.content.selection().unwrap_or_default();
    if selected.is_empty() {
        return Task::none();
    }
    let wrapped = format!("{before}{selected}{after}");
    let current = state.editor.text();
    let start = current.find(&selected).unwrap_or(0);
    let mut updated = String::new();
    updated.push_str(&current[..start]);
    updated.push_str(&wrapped);
    updated.push_str(&current[start + selected.len()..]);
    state.editor.push_undo();
    state.editor.content = text_editor::Content::with_text(&updated);
    state.autosave.mark_edited();
    sync_preview(state);
    Task::none()
}

fn format_line(state: &mut AppState, prefix: &str) -> Task<Message> {
    let current = state.editor.text();
    let mut updated = String::with_capacity(current.len() + prefix.len());
    for line in current.lines() {
        updated.push_str(prefix);
        updated.push_str(line);
        updated.push('\n');
    }
    state.editor.push_undo();
    state.editor.content =
        text_editor::Content::with_text(updated.trim_end_matches('\n'));
    state.autosave.mark_edited();
    sync_preview(state);
    Task::none()
}

fn sync_preview(state: &mut AppState) {
    state.preview_items = iced::widget::markdown::parse(&state.editor.text()).collect();
}

fn apply_setting(state: &mut AppState, change: SettingChange) -> Task<Message> {
    let is_color_edit = matches!(
        change,
        SettingChange::Accent(_) | SettingChange::DefaultColor(_)
    );
    match change {
        SettingChange::Theme(theme) => state.config.appearance.theme = theme,
        SettingChange::Accent(value) => state.config.appearance.accent = value,
        SettingChange::FontFamily(value) => state.config.appearance.font_family = value,
        SettingChange::FontSize(size) => state.config.appearance.font_size = size,
        SettingChange::EditorFont(value) => state.config.editor.font_family = value,
        SettingChange::EditorFontSize(size) => state.config.editor.font_size = size,
        SettingChange::Scale(scale) => state.config.appearance.ui_scale = scale,
        SettingChange::WindowOpacity(opacity) => {
            state.config.appearance.window_opacity = opacity
        }
        SettingChange::Autosave(ms) => {
            state.config.general.autosave_ms = ms;
            state.autosave.set_interval(ms);
        }
        SettingChange::DefaultTitle(title) => state.config.general.default_title = title,
        SettingChange::DefaultColor(color) => state.config.general.default_color = color,
        SettingChange::WordWrap(value) => state.config.editor.word_wrap = value,
        SettingChange::ShowWords(value) => state.config.editor.show_word_count = value,
        SettingChange::ShowChars(value) => state.config.editor.show_char_count = value,
        SettingChange::MarkdownPreview(value) => {
            state.config.editor.markdown_preview = value
        }
        SettingChange::LineSpacing(value) => state.config.editor.line_spacing = value,
        SettingChange::Compact(value) => state.config.appearance.compact = value,
        SettingChange::Animations(value) => state.config.appearance.animations = value,
        SettingChange::HighContrast(value) => {
            state.config.appearance.high_contrast = value
        }
        SettingChange::LaunchStartup(value) => {
            state.config.general.launch_on_startup = value;
            if let Err(error) = crate::platform::set_startup(value) {
                state.toast = Some(error.to_string());
            }
        }
        SettingChange::MinimizeTray(value) => {
            state.config.general.minimize_to_tray = value
        }
        SettingChange::RestoreNotes(value) => {
            state.config.general.restore_open_notes = value
        }
        SettingChange::ConfirmDelete(value) => {
            state.config.general.confirm_delete = value
        }
        SettingChange::Language(value) => state.config.general.language = value,
        SettingChange::AutoBackups(value) => state.config.data.automatic_backups = value,
        SettingChange::BackupInterval(hours) => {
            state.config.data.backup_interval_hours = hours
        }
        SettingChange::BackupLocation(value) => {
            state.config.data.backup_location = Some(value)
        }
        SettingChange::Repository(value) => state.config.repository_url = value,
    }
    if !is_color_edit {
        state.config.sanitize();
    }
    state.persist_config();
    Task::none()
}

fn handle_dialog(state: &mut AppState) -> Task<Message> {
    let Some(dialog) = state.dialog.take() else {
        return Task::none();
    };
    match dialog.kind {
        DialogKind::ConfirmDelete { note_id, permanent } => {
            trash_note_task(state, &note_id, permanent)
        }
        DialogKind::EmptyTrash => empty_trash(state),
        DialogKind::NewFolder => {
            let name = dialog.value.trim().to_owned();
            if name.is_empty() {
                state.toast = Some("Folder name cannot be empty".to_owned());
                return Task::none();
            }
            let folder = Folder::new(name, "#E7EFE2");
            let db = Arc::clone(&state.database);
            Task::perform(
                async move { db.with(|conn| repository::save_folder(conn, &folder)) },
                |result| Message::NoteChanged(result.map_err(|error| error.to_string())),
            )
        }
        DialogKind::RenameFolder { id } => {
            let name = dialog.value.trim().to_owned();
            if name.is_empty() {
                return Task::none();
            }
            let db = Arc::clone(&state.database);
            Task::perform(
                async move {
                    db.with(|conn| {
                        let mut folder = repository::list_folders(conn)?
                            .into_iter()
                            .find(|folder| folder.id == id)
                            .ok_or_else(|| {
                                SoftfernError::Database("Folder missing".to_owned())
                            })?;
                        folder.name = name;
                        repository::save_folder(conn, &folder)
                    })
                },
                |result| Message::NoteChanged(result.map_err(|error| error.to_string())),
            )
        }
        DialogKind::NewTag => {
            let name = dialog.value.trim().to_owned();
            if name.is_empty() {
                return Task::none();
            }
            let tag = Tag::new(name, "#DCEBD9");
            let db = Arc::clone(&state.database);
            Task::perform(
                async move { db.with(|conn| repository::save_tag(conn, &tag)) },
                |result| Message::NoteChanged(result.map_err(|error| error.to_string())),
            )
        }
        DialogKind::RenameTag { id } => {
            let name = dialog.value.trim().to_owned();
            let db = Arc::clone(&state.database);
            Task::perform(
                async move { db.with(|conn| repository::rename_tag(conn, &id, &name)) },
                |result| Message::NoteChanged(result.map_err(|error| error.to_string())),
            )
        }
        DialogKind::ManageFolder { id, color } => {
            let color_task = if dialog.secondary == color {
                Task::none()
            } else {
                update(
                    state,
                    Message::FolderColor(id.clone(), dialog.secondary.clone()),
                )
            };
            let name = dialog.value.trim();
            if name.is_empty() {
                color_task
            } else {
                let db = Arc::clone(&state.database);
                let name = name.to_owned();
                let rename = Task::perform(
                    async move {
                        db.with(|conn| {
                            let mut folder = repository::list_folders(conn)?
                                .into_iter()
                                .find(|folder| folder.id == id)
                                .ok_or_else(|| {
                                    SoftfernError::Database("Folder missing".to_owned())
                                })?;
                            folder.name = name;
                            repository::save_folder(conn, &folder)
                        })
                    },
                    |result| {
                        Message::NoteChanged(result.map_err(|error| error.to_string()))
                    },
                );
                Task::batch([color_task, rename])
            }
        }
        DialogKind::ManageTag { id, color } => {
            let color_task = if dialog.secondary == color {
                Task::none()
            } else {
                update(
                    state,
                    Message::TagColor(id.clone(), dialog.secondary.clone()),
                )
            };
            let name = dialog.value.trim();
            if name.is_empty() {
                color_task
            } else {
                let db = Arc::clone(&state.database);
                let name = name.to_owned();
                let rename = Task::perform(
                    async move { db.with(|conn| repository::rename_tag(conn, &id, &name)) },
                    |result| {
                        Message::NoteChanged(result.map_err(|error| error.to_string()))
                    },
                );
                Task::batch([color_task, rename])
            }
        }
        DialogKind::SetRepository => {
            match crate::config::validate_repository_url(&dialog.value) {
                Ok(url) => {
                    state.config.repository_url = url;
                    state.persist_config();
                    state.toast = Some("Repository saved".to_owned());
                }
                Err(error) => state.toast = Some(error.to_string()),
            }
            Task::none()
        }
        DialogKind::RestoreBackup { file } => {
            let backup_dir = crate::backup_dir().unwrap_or_default();
            let Some(backup) =
                state.backups.iter().find(|info| info.file == file).cloned()
            else {
                state.toast = Some("Backup not found".to_owned());
                return Task::none();
            };
            let db = Arc::clone(&state.database);
            Task::perform(
                async move {
                    crate::services::backup::restore_backup(&db, &backup_dir, &backup)
                },
                |result| {
                    Message::RestoreResult(result.map_err(|error| error.to_string()))
                },
            )
        }
        DialogKind::ResetSettings => update(state, Message::ResetSettings),
        DialogKind::Alert { body, .. } => {
            state.toast = Some(body);
            Task::none()
        }
        DialogKind::Shortcut { action } => {
            let combo = crate::shortcuts::canonical_combo(&dialog.value);
            match combo {
                Some(combo) => {
                    state.config.shortcuts.insert(action, combo);
                    state.config.sanitize();
                    state.persist_config();
                }
                None => state.toast = Some("Invalid shortcut combination".to_owned()),
            }
            Task::none()
        }
    }
}

fn empty_trash(state: &AppState) -> Task<Message> {
    let db = Arc::clone(&state.database);
    Task::perform(async move { db.with(repository::empty_trash) }, |result| {
        Message::NotesEmptied(result.map_err(|error| error.to_string()))
    })
}

async fn import_pick() -> std::result::Result<Vec<Note>, SoftfernError> {
    let file = rfd::FileDialog::new()
        .add_filter("Notes", crate::services::import::supported_extensions())
        .pick_file()
        .ok_or_else(|| SoftfernError::Import("No file selected".to_owned()))?;
    crate::services::import::import_file(&file)
}

fn export_task(state: &AppState, selected: Option<Vec<String>>) -> Task<Message> {
    let notes: Vec<Note> = match selected {
        Some(ids) => state
            .notes
            .iter()
            .filter(|note| ids.contains(&note.id))
            .cloned()
            .collect(),
        None => state.notes.clone(),
    };
    Task::perform(
        async move {
            let chosen = rfd::FileDialog::new()
                .add_filter("Notes", &["json", "txt", "md"])
                .save_file()
                .ok_or_else(|| {
                    SoftfernError::Export("No destination selected".to_owned())
                })?;
            let format = match chosen
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("json")
            {
                "txt" => crate::services::export::ExportFormat::Txt,
                "md" | "markdown" => crate::services::export::ExportFormat::Markdown,
                _ => crate::services::export::ExportFormat::Json,
            };
            crate::services::export::export_notes(&notes, &chosen, format)?;
            Ok(chosen.to_string_lossy().to_string())
        },
        |result: std::result::Result<String, SoftfernError>| {
            Message::NotesExported(result.map_err(|error| error.to_string()))
        },
    )
}

fn handle_tray(state: &mut AppState, action: &str) -> Task<Message> {
    match action {
        "open" => {
            if let Some(id) = state.main_window {
                Task::batch([window::gain_focus(id), window::minimize(id, false)])
            } else {
                Task::none()
            }
        }
        "new" => update(state, Message::NewNote),
        "sticky" => update(state, Message::NewSticky),
        "show" => update(state, Message::ShowAllSticky),
        "hide" => update(state, Message::HideAllSticky),
        "settings" => update(state, Message::Navigate(Navigation::Settings)),
        "quit" => Task::batch([flush_all(state), iced::exit()]),
        _ => Task::none(),
    }
}

// ---------------------------------------------------------------------------
// Subscriptions and view
// ---------------------------------------------------------------------------

pub fn subscription(state: &AppState) -> Subscription<Message> {
    let mut subscriptions = vec![
        iced::time::every(Duration::from_millis(200)).map(|_| Message::AutosaveTick),
        iced::time::every(Duration::from_millis(300)).map(|_| Message::TrayTick),
        iced::keyboard::listen().map(|event| match event {
            iced::keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                ..
            } => Message::KeyPressed(key, physical_key, modifiers),
            _ => Message::Noop,
        }),
        softfern_core::ui::theme::system_theme_changes()
            .map(|mode| Message::SystemThemeChanged(mode.is_dark())),
        window::close_requests().map(Message::CloseRequested),
        window::close_events().map(Message::WindowClosed),
        window::resize_events().map(|(id, size)| Message::WindowResized(id, size)),
    ];
    if state.tray_rx.is_some() {
        // The receiver is drained by the 300 ms tick above.
    }
    Subscription::batch(subscriptions.drain(..))
}

pub fn view(state: &AppState, window_id: window::Id) -> iced::Element<'_, Message> {
    if let Some(sticky) = state
        .sticky_by_window
        .get(&window_id)
        .and_then(|note_id| state.sticky.get(note_id))
    {
        return sticky_window::view(state, sticky);
    }
    main_window::view(state)
}

pub fn title(state: &AppState, window_id: window::Id) -> String {
    if let Some(sticky) = state
        .sticky_by_window
        .get(&window_id)
        .and_then(|note_id| state.sticky.get(note_id))
    {
        return if sticky.editor.title.trim().is_empty() {
            crate::APP_NAME.to_owned()
        } else {
            sticky.editor.title.clone()
        };
    }
    crate::APP_NAME.to_owned()
}
