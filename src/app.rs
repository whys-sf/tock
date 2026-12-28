//! The Tock application: state, commands, and the interface drawn each frame.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cpui::{
    Align, App, AppControl, Appearance, Bitmap, ButtonVariant, Color, ColorStop, Date, FileDialog,
    FileDialogOutcome, Font, GradientShape, IconName, Key, Keymap, Locale, Motion, Options,
    Path as DrawPath, Rect, Response, Scrollbar, Shortcut, Sizing, StrokeStyle, Style, Theme, Time,
    Ui, Window,
};

use crate::ai;
use crate::art;
use crate::i18n::{self, Strings};
use crate::model::{self, Group, GroupKind, Priority, Stage, Store, Task, Trash, View};
use crate::pet;
use crate::pet_sheet::{self, BundledPet, InstalledPet, SpriteAnim};
use crate::plugins::{self, PluginConfig, PluginManifest, PluginRunOutcome};
use crate::settings::{
    Accent, AiProvider, Backdrop, CloseAction, Lang, Layout, Page, SidebarMode, StylePreset,
    ThemeMode, UiSkin,
};
use crate::style::{self, Look};
use crate::theme;
use crate::theme_pack::{self, ThemePack};
use crate::tray::{self, Tray, TrayCommand};
use crate::wallpaper;
use cpui::Waker;

cpui::actions! {
    /// Everything that can be triggered from a key binding, a menu or a toast.
    pub enum Command {
        /// Focus the quick-add field.
        NewTask = "new-task",
        /// Open the full editor for a new task.
        NewTaskDetails = "new-task-details",
        /// Focus the search field.
        Search = "search",
        ShowAll = "show-all",
        ShowToday = "show-today",
        ShowUpcoming = "show-upcoming",
        ShowCompleted = "show-completed",
        /// Show the overview of every project.
        ShowProjects = "show-projects",
        /// Undo the last removal, from the toast button.
        Undo = "undo",
        /// The same undo, from the keyboard while no text field has focus.
        UndoKey = "undo-key",
        /// Open the settings dialog.
        Settings = "settings",
        /// Toggle the command palette.
        CommandPalette = "command-palette",
    }
}

/// Key bindings for the commands.
pub fn keymap() -> Keymap {
    Keymap::new()
        .bind("mod-n", Command::NewTask)
        .bind("mod-shift-n", Command::NewTaskDetails)
        .bind("mod-f", Command::Search)
        .bind("mod-1", Command::ShowAll)
        .bind("mod-2", Command::ShowToday)
        .bind("mod-3", Command::ShowUpcoming)
        .bind("mod-4", Command::ShowCompleted)
        .bind("mod-5", Command::ShowProjects)
        .bind("mod-z", Command::UndoKey)
        .bind("mod-,", Command::Settings)
        .bind("mod-k", Command::CommandPalette)
}

/// Seconds since the Unix epoch.
pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

/// Converts a minute-of-day into a CPUI time.
pub fn minutes_to_time(minute: u16) -> Option<Time> {
    Time::new((minute / 60) as u8, (minute % 60) as u8)
}

/// Converts a CPUI time into minutes after midnight.
pub fn time_to_minutes(time: Time) -> u16 {
    u16::from(time.hour()) * 60 + u16::from(time.minute())
}

/// The local time of day in minutes after midnight (0..1440).
pub fn local_minute_now() -> u16 {
    #[cfg(unix)]
    {
        let now = unix_now() as libc::time_t;
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        // SAFETY: localtime_r writes into the zeroed `tm` and reads the stack-allocated `now`.
        let ok = unsafe { !libc::localtime_r(&now, &mut tm).is_null() };
        if ok && (0..24).contains(&tm.tm_hour) && (0..60).contains(&tm.tm_min) {
            return tm.tm_hour as u16 * 60 + tm.tm_min as u16;
        }
    }
    ((unix_now().rem_euclid(86_400)) / 60) as u16
}

/// Where the store lives: the platform's application data folder, or `TOCK_DATA_DIR` when set.
pub fn default_store_path() -> PathBuf {
    if let Some(dir) = std::env::var_os("TOCK_DATA_DIR") {
        return PathBuf::from(dir).join("tock.json");
    }
    let home = std::env::var_os("HOME").map_or_else(PathBuf::new, PathBuf::from);
    #[cfg(target_os = "macos")]
    {
        home.join("Library/Application Support/Tock/tock.json")
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map_or(home, PathBuf::from)
            .join("Tock")
            .join("tock.json")
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map_or_else(|| home.join(".local/share"), PathBuf::from)
            .join("tock")
            .join("tock.json")
    }
}

/// A task being edited in the detail sheet. `id` is `None` for a new task.
#[derive(Clone, Debug)]
struct TaskDraft {
    id: Option<u64>,
    title: String,
    notes: String,
    project: u64,
    priority: Priority,
    due: Option<Date>,
    stage: Stage,
    scheduled: Option<Time>,
    duration_min: u16,
    /// What is typed in the sheet's follow-up box, not saved with the task.
    follow_up_draft: String,
    tried: bool,
}

/// How a project created in the project dialog should be used once it is saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProjectMode {
    /// Open the new project right away, unless the overview is showing.
    Normal,
    /// Make it the target of quick-added tasks and stay where we are.
    QuickTarget,
    /// Assign it to the task open in the detail sheet and stay in the sheet.
    TaskSheet,
}

/// The project being created or edited.
#[derive(Clone, Debug)]
struct ProjectDraft {
    id: Option<u64>,
    name: String,
    description: String,
    color: u8,
    tried: bool,
    mode: ProjectMode,
}

/// What the sheet's buttons asked for this frame.
enum SheetAction {
    Save,
    Delete,
    Cancel,
}

/// Which empty view is shown.
#[derive(Clone, Copy)]
enum Empty {
    View(View),
    Search,
}

/// What an empty view's button does.
#[derive(Clone, Copy)]
enum EmptyAction {
    NewTask,
    Upcoming,
}

/// A due-date chip: its text, ink color and background tint.
struct Chip {
    label: String,
    color: Color,
    tint: Color,
}

/// What a command palette row runs.
#[derive(Clone, Debug)]
enum PaletteAction {
    NewTask,
    CycleAppearance,
    OpenSettings,
    View(View),
    OpenTask(u64),
    ApplyPreset(StylePreset),
}

/// One row in the command palette.
struct PaletteItem {
    label: String,
    hint: String,
    /// Short category or project shown dim on the right of the row.
    tag: String,
    icon: IconName,
    action: PaletteAction,
}

/// The application.
/// The sprite pet currently on the desktop: a curated one bundled in the app, or one the
/// user installed from a ZIP.
enum ActiveSprite {
    Bundled(&'static BundledPet),
    Installed(InstalledPet),
}

impl ActiveSprite {
    fn id(&self) -> &str {
        match self {
            ActiveSprite::Bundled(pet) => pet.id,
            ActiveSprite::Installed(pet) => &pet.id,
        }
    }

    fn version(&self) -> u8 {
        match self {
            ActiveSprite::Bundled(pet) => pet.version,
            ActiveSprite::Installed(pet) => pet.version,
        }
    }
}

pub struct Tock {
    store: Store,
    /// Where to save; `None` keeps everything in memory, as tests do.
    storage: Option<PathBuf>,
    /// Text in the search field. When it holds anything but spaces, results replace the view.
    query: String,
    search_focused: bool,
    /// Text in the quick-add field.
    draft: String,
    /// Set to hand keyboard focus to the quick-add field on the next pass.
    quick_focus: bool,
    /// Set to hand keyboard focus to the search field on the next pass.
    search_focus: bool,
    /// Whether the quick-add field had focus at the end of the last frame.
    quick_focused: bool,
    editor: Option<TaskDraft>,
    /// Whether the task sheet's optional time and duration block is open.
    task_schedule_open: bool,
    project_dialog: Option<ProjectDraft>,
    deleting_project: Option<u64>,
    clearing_completed: bool,
    /// Removals that can still be undone, newest last.
    trash: Vec<Trash>,
    /// The project quick-added tasks go to outside a project view.
    last_project: u64,
    today: Date,
    /// The page shown in the settings window.
    settings_page: SettingsPage,
    /// Whether the appearance page's advanced customization section is expanded.
    settings_advanced_open: bool,
    /// Whether the legacy materials under "More materials" are shown.
    settings_more_skins_open: bool,
    /// What is typed in the settings window's search box, and whether it had focus.
    settings_search: String,
    settings_search_focused: bool,
    /// The AI field being edited inline, with the value it had before editing.
    settings_edit: Option<(AiField, String)>,
    /// Whether the main area shows the plugin marketplace instead of a task view.
    market_open: bool,
    /// Plugin manifests currently known: bundled ones plus external folders under `plugin_dir`.
    plugin_catalog: Vec<PluginManifest>,
    /// Whether the marketplace is showing one plugin's detail page instead of the list.
    plugin_detail_open: bool,
    /// Whether the marketplace is showing the global run history.
    plugin_history_open: bool,
    /// The expanded report in the run history: (plugin id, run completion time).
    plugin_history_expanded: Option<(String, i64)>,
    /// Which bar of the sidebar week chart is under the pointer, if any.
    week_hover: Option<usize>,
    plugin_errors: Vec<String>,
    plugin_selected: Option<String>,
    plugin_dir: Option<PathBuf>,
    /// The plugin running on a background thread: id, trigger and the channel delivering its
    /// result.
    plugin_rx: Option<(String, plugins::RunTrigger, Receiver<PluginRunOutcome>)>,
    /// Toasts and modal dialogs requested by plugins through the host actions API.
    plugin_toasts: VecDeque<plugins::PluginToast>,
    plugin_dialogs: VecDeque<plugins::PluginDialog>,
    /// Settings-body scroll position seen last frame, until when its scrollbar stays visible,
    /// and the pointer drag on that scrollbar (start y, start offset).
    settings_scroll_seen: f32,
    settings_scroll_until: Option<Instant>,
    settings_scroll_grab: Option<(f32, f32)>,
    /// State of the AI connectivity test, and the channel that delivers its outcome.
    ai_test: AiTestState,
    ai_rx: Option<Receiver<ai::Outcome>>,
    /// Whether the background runner has run its first update and opened the main window.
    started: bool,
    /// Set when a freshly opened window should take the current themes, appearance and locale.
    style_pending: bool,
    settings_style_pending: bool,
    /// Left edge for the sidebar toggle: just past the window buttons, in points.
    title_left: f32,
    /// How far the macOS window buttons were shifted the last time they were placed.
    button_inset: f32,
    /// Where the main window was last seen, restored when the tray opens it again.
    window_position: Option<(f32, f32)>,
    window_size: Option<(f32, f32)>,
    /// The tray icon and whether installing it was attempted.
    tray: Option<Tray>,
    tray_tried: bool,
    tray_lang: Option<Lang>,
    /// Waker from `update`, used to ask the background runner to sync the pet window.
    waker: Option<Waker>,
    /// Desktop pet window state.
    pet_input_open: bool,
    pet_reminder_open: bool,
    pet_focus_pending: bool,
    pet_happy_until: Option<Instant>,
    pet_project: Option<u64>,
    pet_draft: String,
    /// Where the pet sits on screen (top-left of the pet itself), kept fixed while panels open.
    pet_anchor: Option<(f32, f32)>,
    /// Whether the project picker grid inside the pet input card is expanded.
    pet_projects_open: bool,
    /// Animation clock and short action timers for the pet.
    pet_born: Instant,
    pet_remind_until: Option<Instant>,
    /// Window size of the last pet frame, so resizes only move the window when the panel
    /// opens or closes, while ordinary frames follow the window as the user drags it.
    pet_layout: Option<(f32, f32)>,
    /// Sprite pet state: decoded spritesheet of the pet on screen, idle-frame previews of
    /// bundled and installed pets, and the last ZIP import error.
    pet_sheet: Option<(String, pet_sheet::Sheet)>,
    pet_previews: HashMap<String, Bitmap>,
    pet_hovered: bool,
    pet_pressed: bool,
    pet_running_left: bool,
    pet_last_x: Option<f32>,
    pet_dragging: bool,
    pet_drag_moved: bool,
    pet_import_error: Option<String>,
    /// Test hook: fixed local day and minutes for the morning reminder scheduler.
    pet_clock: Option<(String, u32)>,
    /// User themes loaded from the app data `themes/` folder (excluding built-in themes).
    themes: Vec<ThemePack>,
    /// Timer for the animated wallpaper.
    theme_clock: Instant,
    /// Task last opened in the details sheet or picked in a row (session only).
    selected_task: Option<u64>,
    /// Project filter on the board (None shows every project).
    board_project: Option<u64>,
    /// Command palette state (session only).
    palette_open: bool,
    palette_query: String,
    palette_index: usize,
    palette_focus_pending: bool,
}

/// Resolves the active theme pack's paired palettes, or the Winc themes when the default
/// theme is selected. `custom` holds user themes loaded from the `themes/` folder.
pub fn store_themes(store: &Store, custom: &[ThemePack]) -> (Theme, Theme) {
    let settings = &store.settings;
    if let Some(pack) = settings
        .theme
        .as_deref()
        .and_then(|id| theme_pack::find(id, custom))
    {
        return theme::themes_from_pack(pack, settings.style.skin);
    }
    theme::themes_for(
        &settings.theme_light,
        &settings.theme_dark,
        settings.accent_override,
        settings.style.skin,
    )
}

/// The main window's CPUI options, derived from the saved settings. Used for the first launch
/// and whenever the tray reopens the window after it was closed.
pub fn window_options(
    store: &Store,
    custom_themes: &[ThemePack],
    position: Option<(f32, f32)>,
    size: Option<(f32, f32)>,
) -> Options {
    let settings = &store.settings;
    let (theme_light, theme_dark) = store_themes(store, custom_themes);
    let (width, height) = size.unwrap_or((1080.0, 744.0));
    let mut options = Options::new("Tock")
        .size(width, height)
        .min_size(880, 600)
        // On macOS the content extends under a transparent title bar, so only the traffic
        // lights sit over the top-left of our own layout (like Winc).
        .integrated_title_bar(true)
        .appearance(match settings.mode {
            ThemeMode::System => Appearance::System,
            ThemeMode::Light => Appearance::Light,
            ThemeMode::Dark => Appearance::Dark,
        })
        .themes(theme_light, theme_dark)
        .locale(match settings.lang {
            Lang::Zh => Locale::zh_cn(),
            Lang::En => Locale::en(),
        })
        .fonts(style::font_set())
        .keymap(keymap());
    if let Some((x, y)) = position {
        options = options.position(x, y);
    }
    // Windows and Linux show this in the taskbar; macOS takes its icon from the .app bundle.
    if let Ok(icon) = Bitmap::from_png(include_bytes!("../assets/icon-256.png")) {
        options = options.icon(icon);
    }
    options
}

impl Tock {
    /// Creates the app around a loaded store, inside an already open window (tests and previews).
    pub fn new(mut store: Store, storage: Option<PathBuf>) -> Tock {
        // Normalizes legacy files and keeps the style skin fields in sync.
        store.normalize();
        let settings_advanced_open = store.settings.style.preset == StylePreset::Custom;
        let settings_more_skins_open = UiSkin::LEGACY.contains(&store.settings.style.skin);
        // A remembered project view falls back to all tasks when that project does not exist.
        if let View::Project(id) = store.settings.view
            && store.project(id).is_none()
        {
            store.settings.view = View::All;
        }
        // User themes live as JSON files under the data folder's `themes/` directory. Older
        // files kept them inline in `tock.json`; migrate those into the folder once.
        let (themes, _) = if let Some(storage) = &storage {
            let dir = theme_pack::themes_dir(storage);
            let legacy = std::mem::take(&mut store.settings.themes);
            for pack in legacy {
                let _ = theme_pack::save_theme(&dir, &pack);
            }
            theme_pack::scan_external(&dir)
        } else {
            (std::mem::take(&mut store.settings.themes), Vec::new())
        };
        // A theme pack selection whose pack is gone falls back to the Winc themes.
        if let Some(id) = store.settings.theme.as_deref()
            && theme_pack::find(id, &themes).is_none()
        {
            store.settings.theme = None;
        }
        // A sprite pet selection whose pet is gone falls back to the built-in character.
        if let Some(id) = store.settings.pet.sprite.as_deref()
            && pet_sheet::bundled(id).is_none()
            && !store.installed_pets.iter().any(|pet| pet.id == id)
        {
            store.settings.pet.sprite = None;
        }
        let last_project = match store.settings.view {
            View::Project(id) => id,
            _ => store.projects.first().map_or(1, |project| project.id),
        };
        let plugin_dir = storage.as_deref().map(plugins::plugins_dir);
        let (plugin_catalog, plugin_errors) = plugins::catalog(plugin_dir.as_deref());
        let plugin_selected = plugin_catalog.first().map(|manifest| manifest.id.clone());
        Tock {
            store,
            storage,
            query: String::new(),
            search_focused: false,
            draft: String::new(),
            quick_focus: false,
            search_focus: false,
            quick_focused: false,
            editor: None,
            task_schedule_open: false,
            project_dialog: None,
            deleting_project: None,
            clearing_completed: false,
            trash: Vec::new(),
            last_project,
            today: Date::today(),
            settings_page: SettingsPage::General,
            settings_advanced_open,
            settings_more_skins_open,
            settings_search: String::new(),
            settings_search_focused: false,
            settings_edit: None,
            market_open: false,
            plugin_catalog,
            plugin_detail_open: false,
            plugin_history_open: false,
            plugin_history_expanded: None,
            week_hover: None,
            plugin_errors,
            plugin_selected,
            plugin_dir,
            plugin_rx: None,
            plugin_toasts: VecDeque::new(),
            plugin_dialogs: VecDeque::new(),
            settings_scroll_seen: 0.0,
            settings_scroll_until: None,
            settings_scroll_grab: None,
            ai_test: AiTestState::Idle,
            ai_rx: None,
            started: false,
            style_pending: false,
            settings_style_pending: false,
            title_left: 0.0,
            button_inset: 0.0,
            window_position: None,
            window_size: None,
            tray: None,
            tray_tried: false,
            tray_lang: None,
            waker: None,
            pet_input_open: false,
            pet_reminder_open: false,
            pet_focus_pending: false,
            pet_happy_until: None,
            pet_project: None,
            pet_draft: String::new(),
            pet_anchor: None,
            pet_projects_open: false,
            pet_born: Instant::now(),
            pet_remind_until: None,
            pet_layout: None,
            pet_sheet: None,
            pet_previews: HashMap::new(),
            pet_hovered: false,
            pet_pressed: false,
            pet_running_left: false,
            pet_last_x: None,
            pet_dragging: false,
            pet_drag_moved: false,
            pet_import_error: None,
            pet_clock: None,
            themes,
            theme_clock: Instant::now(),
            selected_task: None,
            board_project: None,

            palette_open: false,
            palette_query: String::new(),
            palette_index: 0,
            palette_focus_pending: false,
        }
    }

    /// The document. Exposed for tests and tools.
    pub fn store(&self) -> &Store {
        &self.store
    }

    fn lang(&self) -> Lang {
        self.store.settings.lang
    }

    fn strings(&self) -> &'static Strings {
        i18n::strings(self.lang())
    }

    fn view(&self) -> View {
        self.store.settings.view
    }

    fn is_searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    fn persist(&mut self) {
        if let Some(path) = &self.storage
            && let Err(error) = self.store.save(path)
        {
            eprintln!("tock: could not save to {}: {error}", path.display());
        }
    }

    /// The project quick-added tasks go to outside a project view.
    fn default_project(&self) -> u64 {
        if self.store.project(self.last_project).is_some() {
            self.last_project
        } else {
            self.store.projects.first().map_or(1, |project| project.id)
        }
    }

    /// The project and due date a new task gets on the current page and view.
    fn new_task_defaults(&self) -> (u64, Option<Date>) {
        match self.store.settings.style.page {
            Page::Board => (self.default_project(), None),
            Page::List => match self.view() {
                View::Project(id) => (id, None),
                View::Today => (self.default_project(), Some(self.today)),
                View::Upcoming => (self.default_project(), Some(self.today.add_days(1))),
                _ => (self.default_project(), None),
            },
        }
    }

    fn project_snapshot(&self) -> Vec<(u64, String)> {
        self.store
            .projects
            .iter()
            .map(|project| (project.id, project.name.clone()))
            .collect()
    }

    fn select_view(&mut self, ui: &mut Ui<'_>, view: View) {
        if let View::Project(id) = view
            && self.store.project(id).is_none()
        {
            return;
        }
        self.market_open = false;
        self.plugin_detail_open = false;
        self.plugin_history_open = false;
        if self.store.settings.style.page != Page::List {
            self.store.settings.style.page = Page::List;
            self.store.settings.style.mark_custom();
        }
        self.store.settings.view = view;
        self.query.clear();
        self.persist();
        ui.request_repaint();
    }

    fn apply_mode(&mut self, ui: &mut Ui<'_>, mode: ThemeMode) {
        self.store.settings.mode = mode;
        ui.set_appearance(match mode {
            ThemeMode::System => Appearance::System,
            ThemeMode::Light => Appearance::Light,
            ThemeMode::Dark => Appearance::Dark,
        });
        self.apply_themes(ui);
    }

    /// Applies the chosen light/dark Winc themes, with the optional accent override.
    fn apply_themes(&mut self, ui: &mut Ui<'_>) {
        let (light, dark) = store_themes(&self.store, &self.themes);
        ui.set_themes(light, dark);
    }

    fn active_theme_pack(&self) -> Option<&ThemePack> {
        let id = self.store.settings.theme.as_deref()?;
        theme_pack::find(id, &self.themes)
    }

    /// Applies the saved appearance, colours and locale when a window is (re)opened, so a
    /// window created after the user changed settings inside the app still matches them.
    fn apply_window_style(&mut self, ui: &mut Ui<'_>) {
        ui.set_appearance(match self.store.settings.mode {
            ThemeMode::System => Appearance::System,
            ThemeMode::Light => Appearance::Light,
            ThemeMode::Dark => Appearance::Dark,
        });
        ui.set_locale(match self.lang() {
            Lang::Zh => Locale::zh_cn(),
            Lang::En => Locale::en(),
        });
        self.apply_themes(ui);
    }

    fn cycle_appearance(&mut self, ui: &mut Ui<'_>) {
        let next = match self.store.settings.mode {
            ThemeMode::System => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::System,
        };
        self.apply_mode(ui, next);
        self.persist();
    }

    // ----- Commands and task operations -------------------------------------------------

    fn handle_commands(&mut self, ui: &mut Ui<'_>) {
        // While a dialog is up, it has the keyboard; its own buttons handle everything.
        let base_busy = self.editor.is_some()
            || self.project_dialog.is_some()
            || self.deleting_project.is_some()
            || self.clearing_completed;
        if ui.action(Command::CommandPalette) {
            if self.palette_open {
                self.close_palette(ui);
            } else if !base_busy {
                self.open_palette(ui);
            }
        }
        let busy = base_busy || self.palette_open;
        if !busy {
            if ui.action(Command::NewTask) {
                if self.is_searching() {
                    self.query.clear();
                }
                if self.market_open || matches!(self.view(), View::Completed | View::Projects) {
                    self.select_view(ui, View::All);
                }
                self.quick_focus = true;
            }
            if ui.action(Command::NewTaskDetails) {
                self.open_new_task(ui);
            }
            if ui.action(Command::Search) {
                self.market_open = false;
                self.search_focus = true;
            }
            let views = [
                (Command::ShowAll, View::All),
                (Command::ShowToday, View::Today),
                (Command::ShowUpcoming, View::Upcoming),
                (Command::ShowCompleted, View::Completed),
                (Command::ShowProjects, View::Projects),
            ];
            for (command, view) in views {
                if ui.action(command) {
                    self.select_view(ui, view);
                }
            }
            if ui.action(Command::Settings) {
                self.open_settings(ui);
            }
        }
        // Undo from a toast button always works; the shortcut leaves text fields their own undo.
        let from_toast = ui.action(Command::Undo);
        let from_keys = ui.action(Command::UndoKey) && !busy && self.can_undo_from_keys();
        if from_toast || from_keys {
            self.undo(ui);
        }
    }

    fn can_undo_from_keys(&self) -> bool {
        !self.quick_focused
            && !self.search_focused
            && self.editor.is_none()
            && self.project_dialog.is_none()
            && self.deleting_project.is_none()
            && !self.clearing_completed
    }

    fn undo(&mut self, ui: &mut Ui<'_>) {
        if let Some(trash) = self.trash.pop() {
            self.store.restore(trash);
            self.persist();
            ui.toast(self.strings().restored)
                .success()
                .icon(IconName::Check);
        }
    }

    fn push_trash(&mut self, trash: Trash) {
        self.trash.push(trash);
        if self.trash.len() > 30 {
            self.trash.remove(0);
        }
    }

    fn undo_toast(&self, ui: &mut Ui<'_>, message: String) {
        ui.toast(message)
            .key("trash")
            .icon(IconName::Trash)
            .action(self.strings().undo, Command::Undo);
    }

    fn toggle_task(&mut self, id: u64) {
        let Some(done) = self
            .store
            .tasks
            .iter()
            .find(|task| task.id == id)
            .map(|task| task.done)
        else {
            return;
        };
        self.store.set_done(id, !done, self.today, unix_now());
        self.persist();
    }

    fn delete_task(&mut self, ui: &mut Ui<'_>, id: u64) {
        let Some(trash) = self.store.delete_task(id) else {
            return;
        };
        let title = match &trash {
            Trash::Tasks(items) => items[0].1.title.clone(),
            Trash::Project { .. } => String::new(),
        };
        self.push_trash(trash);
        self.persist();
        let message = i18n::deleted_task_toast(self.lang(), &title);
        self.undo_toast(ui, message);
    }

    fn delete_project(&mut self, ui: &mut Ui<'_>, id: u64) {
        let Some(trash) = self.store.delete_project(id) else {
            return;
        };
        let name = match &trash {
            Trash::Project { project, .. } => project.name.clone(),
            Trash::Tasks(_) => String::new(),
        };
        if self.view() == View::Project(id) {
            self.store.settings.view = View::Projects;
        }
        if self.last_project == id {
            self.last_project = self.store.projects.first().map_or(1, |project| project.id);
        }
        self.push_trash(trash);
        self.persist();
        let message = i18n::deleted_project_toast(self.lang(), &name);
        self.undo_toast(ui, message);
    }

    fn clear_completed(&mut self, ui: &mut Ui<'_>) {
        let ids: Vec<u64> = self
            .store
            .tasks
            .iter()
            .filter(|task| task.done)
            .map(|task| task.id)
            .collect();
        if ids.is_empty() {
            return;
        }
        let Some(trash) = self.store.delete_tasks(&ids) else {
            return;
        };
        self.push_trash(trash);
        self.persist();
        let message = i18n::cleared_toast(self.lang(), ids.len());
        self.undo_toast(ui, message);
    }

    fn set_priority(&mut self, id: u64, priority: Priority) {
        if let Some(task) = self.store.tasks.iter_mut().find(|task| task.id == id) {
            task.priority = priority;
            self.persist();
        }
    }

    fn move_task(&mut self, id: u64, project: u64) {
        if self.store.project(project).is_none() {
            return;
        }
        if let Some(task) = self.store.tasks.iter_mut().find(|task| task.id == id) {
            task.project = project;
            self.last_project = project;
            self.persist();
        }
    }

    // ----- Opening editors ---------------------------------------------------------------

    fn open_new_task(&mut self, ui: &mut Ui<'_>) {
        self.market_open = false;
        let (project, due) = self.new_task_defaults();
        self.editor = Some(TaskDraft {
            id: None,
            title: String::new(),
            notes: String::new(),
            project,
            priority: Priority::None,
            due,
            stage: Stage::Todo,
            scheduled: None,
            duration_min: 45,
            follow_up_draft: String::new(),
            tried: false,
        });
        self.task_schedule_open = false;
        ui.open_dialog("task");
    }

    fn open_new_project(&mut self, ui: &mut Ui<'_>, mode: ProjectMode) {
        let color = (self.store.projects.len() as u8) % 8;
        self.project_dialog = Some(ProjectDraft {
            id: None,
            name: String::new(),
            description: String::new(),
            color,
            tried: false,
            mode,
        });
        ui.open_dialog("project");
    }

    fn open_edit_project(&mut self, ui: &mut Ui<'_>, id: u64) {
        let Some(project) = self.store.project(id) else {
            return;
        };
        self.project_dialog = Some(ProjectDraft {
            id: Some(id),
            name: project.name.clone(),
            description: project.description.clone(),
            color: project.color,
            tried: false,
            mode: ProjectMode::Normal,
        });
        ui.open_dialog("project");
    }

    fn open_existing(&mut self, ui: &mut Ui<'_>, id: u64) {
        let Some(task) = self.store.tasks.iter().find(|task| task.id == id) else {
            return;
        };
        self.editor = Some(TaskDraft {
            id: Some(id),
            title: task.title.clone(),
            notes: task.notes.clone(),
            project: task.project,
            priority: task.priority,
            due: task.due,
            stage: task.effective_stage(),
            scheduled: task.scheduled_min.and_then(minutes_to_time),
            duration_min: task.duration_min.max(5),
            follow_up_draft: String::new(),
            tried: false,
        });
        self.task_schedule_open = false;
        ui.open_dialog("task");
    }

    fn quick_submit(&mut self, ui: &mut Ui<'_>) {
        let title = self.draft.trim().to_string();
        if title.is_empty() {
            return;
        }
        let (project, due) = self.new_task_defaults();
        self.store.add_task(
            title,
            String::new(),
            project,
            Priority::None,
            due,
            unix_now(),
        );
        self.last_project = project;
        self.draft.clear();
        self.quick_focus = true;
        self.persist();
        ui.request_repaint();
    }

    fn quick_details(&mut self, ui: &mut Ui<'_>) {
        let (project, due) = self.new_task_defaults();
        self.editor = Some(TaskDraft {
            id: None,
            title: self.draft.trim().to_string(),
            notes: String::new(),
            project,
            priority: Priority::None,
            due,
            stage: Stage::Todo,
            scheduled: None,
            duration_min: 45,
            follow_up_draft: String::new(),
            tried: false,
        });
        self.task_schedule_open = false;
        self.draft.clear();
        ui.open_dialog("task");
    }

    fn refresh_day(&mut self, ui: &mut Ui<'_>) {
        let today = Date::today();
        if today != self.today {
            self.today = today;
        }
        // A slow timer keeps "Today" right when the app stays open past midnight.
        ui.request_repaint_after(Duration::from_secs(30));
    }
}

impl Tock {
    // ----- Plugins ---------------------------------------------------------------------

    /// Rescans bundled and external plugin manifests, keeping the selection when possible.
    fn reload_plugins(&mut self) {
        let (catalog, errors) = plugins::catalog(self.plugin_dir.as_deref());
        let selected_still_there = self
            .plugin_selected
            .as_deref()
            .is_some_and(|id| catalog.iter().any(|manifest| manifest.id == id));
        if !selected_still_there {
            self.plugin_selected = catalog.first().map(|manifest| manifest.id.clone());
            self.plugin_detail_open = false;
        }
        self.plugin_catalog = catalog;
        self.plugin_errors = errors;
    }

    fn open_plugin_folder(&self) {
        let Some(dir) = &self.plugin_dir else {
            return;
        };
        let _ = std::fs::create_dir_all(dir);
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open").arg(dir).spawn();
        #[cfg(target_os = "windows")]
        let _ = std::process::Command::new("explorer").arg(dir).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }

    /// Picks up a finished background plugin run and stores its result and history record.
    fn poll_plugin_run(&mut self, ui: &mut Ui<'_>) {
        let Some((id, trigger, receiver)) = &self.plugin_rx else {
            return;
        };
        let (id, trigger) = (id.clone(), *trigger);
        let outcome = match receiver.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(PluginRunOutcome {
                ok: false,
                status: "plugin worker stopped unexpectedly".into(),
                report: String::new(),

                actions: Vec::new(),
            }),
        };
        let Some(outcome) = outcome else {
            return;
        };
        self.plugin_rx = None;
        let at = unix_now();
        let PluginRunOutcome {
            ok,
            mut status,
            report,
            actions,
        } = outcome;
        // Only host interface calls declared in the manifest's permissions run.
        let permissions = self
            .plugin_catalog
            .iter()
            .find(|manifest| manifest.id == id)
            .map(|manifest| manifest.permissions.clone())
            .unwrap_or_default();
        let mut allowed = Vec::new();
        let mut ignored = Vec::new();
        for action in actions {
            if permissions
                .iter()
                .any(|permission| permission == action.permission())
            {
                allowed.push(action);
            } else {
                ignored.push(action.api());
            }
        }
        if !ignored.is_empty() {
            status.push_str(&format!(" · ignored: {}", ignored.join(", ")));
        }
        if let Some(config) = self.store.plugins.configs.get_mut(&id) {
            config.record_run(plugins::RunRecord {
                at,
                trigger,
                ok,
                status,
                report,
            });
        }
        self.apply_plugin_actions(ui, &id, allowed);
        self.persist();
        ui.request_repaint();
    }

    /// Executes the already-permitted host actions returned by a plugin run.
    fn apply_plugin_actions(
        &mut self,
        ui: &mut Ui<'_>,
        plugin_id: &str,
        actions: Vec<plugins::PluginAction>,
    ) {
        for action in actions {
            match action {
                plugins::PluginAction::Toast { level, message } => {
                    self.plugin_toasts
                        .push_back(plugins::PluginToast { level, message });
                }
                plugins::PluginAction::Dialog {
                    title,
                    message,
                    confirm,
                } => {
                    if self.plugin_dialogs.is_empty() {
                        ui.open_dialog("plugin-dialog");
                    }
                    self.plugin_dialogs.push_back(plugins::PluginDialog {
                        title,
                        message,
                        confirm,
                    });
                }
                plugins::PluginAction::ClipboardWrite { text } => {
                    ui.copy_text(text);
                }
                plugins::PluginAction::OpenUrl { url } => {
                    open_external_url(&url);
                }
                plugins::PluginAction::StorageSet { key, value } => {
                    if let Some(config) = self.store.plugins.configs.get_mut(plugin_id) {
                        config.storage.insert(key, value);
                    }
                }
                plugins::PluginAction::StorageDelete { key } => {
                    if let Some(config) = self.store.plugins.configs.get_mut(plugin_id) {
                        config.storage.remove(&key);
                    }
                }
            }
        }
    }

    /// Shows one queued plugin toast in the current window, keeping the rest for later frames.
    fn show_plugin_notices(&mut self, ui: &mut Ui<'_>) {
        if let Some(notice) = self.plugin_toasts.pop_front() {
            let toast = ui.toast(notice.message);
            match notice.level {
                plugins::ToastLevel::Info => {
                    toast.icon(IconName::Info);
                }
                plugins::ToastLevel::Success => {
                    toast.success().icon(IconName::Success);
                }
                plugins::ToastLevel::Warning => {
                    toast.warning().icon(IconName::Alert);
                }
                plugins::ToastLevel::Error => {
                    toast.danger().icon(IconName::Alert);
                }
            }
            if !self.plugin_toasts.is_empty() {
                ui.request_repaint();
            }
        }
    }

    /// Runs a plugin on a background thread so the interface stays responsive.
    fn start_plugin_run(
        &mut self,
        ui: &mut Ui<'_>,
        manifest: &PluginManifest,
        trigger: plugins::RunTrigger,
    ) {
        if self.plugin_rx.is_some() {
            return;
        }
        let Some(config) = self.store.plugins.get(&manifest.id).cloned() else {
            return;
        };
        let id = manifest.id.clone();
        let manifest = manifest.clone();
        let store = self.store.clone();
        let today = self.today;
        let lang = self.lang();
        let (sender, receiver) = channel();
        let waker = ui.waker();
        std::thread::spawn(move || {
            let outcome = plugins::execute(
                &manifest,
                &config.settings,
                &config.storage,
                &store,
                today,
                lang,
            );
            let _ = sender.send(outcome);
            waker.wake();
        });
        self.plugin_rx = Some((id, trigger, receiver));
        ui.request_repaint();
    }

    /// Starts an enabled daily plugin once its configured local time arrives.
    fn poll_plugin_schedule(&mut self, ui: &mut Ui<'_>) {
        if self.plugin_rx.is_some() {
            return;
        }
        let (today, minutes) = plugins::local_now();
        let mut any_scheduled = false;
        let mut due: Option<PluginManifest> = None;
        for manifest in &self.plugin_catalog {
            let Some(config) = self.store.plugins.get(&manifest.id) else {
                continue;
            };
            if !config.enabled || manifest.schedule(&config.settings).is_none() {
                continue;
            }
            any_scheduled = true;
            if plugins::is_due(
                manifest,
                &config.settings,
                minutes,
                &config.last_run_day,
                &today,
            ) {
                due = Some(manifest.clone());
                break;
            }
        }
        if let Some(manifest) = due {
            self.start_plugin_run(ui, &manifest, plugins::RunTrigger::Scheduled);
        } else if any_scheduled {
            ui.request_repaint_after(Duration::from_secs(20));
        }
    }

    fn permission_label(lang: Lang, permission: &str) -> String {
        match (lang, permission) {
            (Lang::Zh, "tasks.read") => "读取待办".into(),
            (Lang::En, "tasks.read") => "Read tasks".into(),
            (Lang::Zh, "ai.summarize") => "调用 AI".into(),
            (Lang::En, "ai.summarize") => "Use AI".into(),
            (Lang::Zh, "ui.toast") => "界面提示".into(),
            (Lang::En, "ui.toast") => "In-app toast".into(),
            (Lang::Zh, "ui.dialog") => "弹框提醒".into(),
            (Lang::En, "ui.dialog") => "Dialog".into(),
            (Lang::Zh, "clipboard.write") => "写入剪贴板".into(),
            (Lang::En, "clipboard.write") => "Clipboard".into(),
            (Lang::Zh, "system.open_url") => "打开链接".into(),
            (Lang::En, "system.open_url") => "Open links".into(),
            (Lang::Zh, "storage") => "插件存储".into(),
            (Lang::En, "storage") => "Storage".into(),
            (_, other) => other.to_string(),
        }
    }

    fn market_view(&mut self, ui: &mut Ui<'_>) {
        if self.plugin_history_open {
            self.plugin_history_page(ui);
            return;
        }
        if self.plugin_detail_open {
            let selected = self
                .plugin_selected
                .clone()
                .filter(|id| {
                    self.plugin_catalog
                        .iter()
                        .any(|manifest| &manifest.id == id)
                })
                .or_else(|| {
                    self.plugin_catalog
                        .first()
                        .map(|manifest| manifest.id.clone())
                });
            if let Some(manifest) = selected
                .as_deref()
                .and_then(|id| {
                    self.plugin_catalog
                        .iter()
                        .find(|manifest| manifest.id == id)
                })
                .cloned()
            {
                self.plugin_detail_page(ui, &manifest);
                return;
            }
            self.plugin_detail_open = false;
        }
        self.plugin_list_page(ui);
    }

    /// The marketplace home: the plugin list, one row card per discovered plugin. Clicking a
    /// card opens that plugin's detail page.
    fn plugin_list_page(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let lang = self.lang();
        let t = ui.theme();
        let title_bar = ui.title_bar_insets();
        let manifests = self.plugin_catalog.clone();
        let running = self.plugin_rx.as_ref().map(|(id, _, _)| id.clone());
        let mut open_plugin: Option<String> = None;
        let mut reload = false;
        let mut open_folder = false;
        let mut open_history = false;
        let mut download_template = false;

        ui.column().w_fill().h_fill().children(|ui| {
            if title_bar.height > 0.0 {
                ui.container(Style::row().w_fill().h(title_bar.height))
                    .drag_window();
            }
            ui.column()
                .w_fill()
                .h_fill()
                .px(32.0)
                .pt(if title_bar.height > 0.0 { 6.0 } else { 26.0 })
                .pb(24.0)
                .gap(14.0)
                .children(|ui| {
                    ui.row().w_fill().items_center().gap(12.0).children(|ui| {
                        ui.text(s.plugin_market)
                            .text_size(28.0)
                            .font_semibold()
                            .w_fill();
                        if ui
                            .button(s.plugin_history)
                            .icon(IconName::History)
                            .outline()
                            .small()
                            .clicked()
                        {
                            open_history = true;
                        }
                        if ui
                            .button(s.plugin_template_download)
                            .icon(IconName::DownloadLine)
                            .outline()
                            .small()
                            .clicked()
                        {
                            download_template = true;
                        }
                        if ui
                            .button(s.plugin_open_folder)
                            .icon(IconName::FolderOpen)
                            .outline()
                            .small()
                            .clicked()
                        {
                            open_folder = true;
                        }
                        if ui
                            .button(s.plugin_reload)
                            .icon(IconName::Refresh)
                            .outline()
                            .small()
                            .clicked()
                        {
                            reload = true;
                        }
                    });

                    if !self.plugin_errors.is_empty() {
                        ui.container(
                            Style::column()
                                .w_fill()
                                .rounded(theme::radius(&ui.theme(), 10.0))
                                .bg(t.danger.alpha(if t.is_dark() { 0.14 } else { 0.07 }))
                                .border(theme::border_width(&ui.theme(), 1.0), t.danger.alpha(0.25))
                                .px(12.0)
                                .py(9.0)
                                .gap(3.0),
                        )
                        .children(|ui| {
                            ui.text(s.plugin_scan_errors)
                                .text_size(12.0)
                                .font_medium()
                                .text_color(t.danger);
                            for error in &self.plugin_errors {
                                ui.text(error).text_size(11.5).text_color(t.danger);
                            }
                        });
                    }

                    ui.scroll().fill().children(|ui| {
                        ui.column()
                            .w_fill()
                            .gap(10.0)
                            .pr(4.0)
                            .pb(6.0)
                            .children(|ui| {
                                if manifests.is_empty() {
                                    ui.container(
                                        Style::column()
                                            .w_fill()
                                            .rounded(theme::radius(&ui.theme(), 14.0))
                                            .bg(t.surface)
                                            .border(theme::border_width(&ui.theme(), 1.0), t.border)
                                            .p(22.0)
                                            .gap(8.0)
                                            .items_center(),
                                    )
                                    .children(|ui| {
                                        ui.icon(IconName::Plug)
                                            .size(26.0)
                                            .text_color(t.muted_foreground);
                                        ui.text(s.plugin_no_plugins).text_size(13.0).muted();
                                    });
                                }
                                for manifest in &manifests {
                                    let installed = self.store.plugins.is_installed(&manifest.id);
                                    let enabled = self
                                        .store
                                        .plugins
                                        .get(&manifest.id)
                                        .is_some_and(|config| config.enabled);
                                    let is_running =
                                        running.as_deref() == Some(manifest.id.as_str());
                                    let (status, status_color, status_bg) = if is_running {
                                        (
                                            s.plugin_running,
                                            t.accent,
                                            t.accent.alpha(if t.is_dark() { 0.18 } else { 0.10 }),
                                        )
                                    } else if !installed {
                                        (s.plugin_status_not_installed, t.muted_foreground, t.muted)
                                    } else if enabled {
                                        (
                                            s.plugin_status_enabled,
                                            t.success,
                                            t.success.alpha(if t.is_dark() { 0.16 } else { 0.10 }),
                                        )
                                    } else {
                                        (s.plugin_status_disabled, t.muted_foreground, t.muted)
                                    };
                                    let schedule = match &manifest.trigger {
                                        plugins::PluginTrigger::Manual => {
                                            s.plugin_manual.to_string()
                                        }
                                        plugins::PluginTrigger::Daily { time } => {
                                            let shown = self
                                                .store
                                                .plugins
                                                .get(&manifest.id)
                                                .and_then(|config| {
                                                    config.settings.get("daily_time")
                                                })
                                                .filter(|text| !text.trim().is_empty())
                                                .map_or(time.as_str(), String::as_str);
                                            s.plugin_daily.replace("{}", shown)
                                        }
                                    };
                                    let icon_bg = t
                                        .muted
                                        .mix(t.accent, if t.is_dark() { 0.12 } else { 0.05 });
                                    let hover_bg = t.muted.mix(t.surface, 0.25);
                                    let card_border = theme::border_width(&t, 1.0);
                                    let card_radius = theme::radius(&t, 14.0);
                                    let card = ui
                                        .container(
                                            Style::row()
                                                .w_fill()
                                                .p(16.0)
                                                .rounded(card_radius)
                                                .items_center()
                                                .gap(14.0)
                                                .bg(t.surface)
                                                .border(card_border, t.border.alpha(0.85)),
                                        )
                                        .hover(move |style| {
                                            style.bg(hover_bg).border(card_border, t.border_strong)
                                        });
                                    let response = card
                                        .children_with_response(|ui| {
                                            ui.container(
                                                Style::row()
                                                    .w(46.0)
                                                    .h(46.0)
                                                    .rounded(theme::radius(&ui.theme(), 12.0))
                                                    .bg(icon_bg)
                                                    .items_center()
                                                    .justify_center(),
                                            )
                                            .children(
                                                |ui| {
                                                    ui.text(&manifest.icon).text_size(23.0);
                                                },
                                            );
                                            ui.column().w_fill().gap(4.0).children(|ui| {
                                                ui.row().items_center().gap(8.0).children(|ui| {
                                                    ui.text(manifest.name(lang))
                                                        .text_size(16.0)
                                                        .font_semibold();
                                                    ui.text(if manifest.bundled {
                                                        s.plugin_builtin
                                                    } else {
                                                        s.plugin_external
                                                    })
                                                    .text_size(11.0)
                                                    .muted();
                                                    ui.text(format!("v{}", manifest.version))
                                                        .text_size(11.0)
                                                        .muted();
                                                });
                                                ui.text(manifest.description(lang))
                                                    .text_size(12.5)
                                                    .text_color(t.muted_foreground)
                                                    .w_fill();
                                                ui.row()
                                                    .items_center()
                                                    .gap_x(6.0)
                                                    .gap_y(4.0)
                                                    .flex_wrap()
                                                    .pt(2.0)
                                                    .children(|ui| {
                                                        ui.container(
                                                            Style::row()
                                                                .h(21.0)
                                                                .px(7.0)
                                                                .rounded(theme::radius(
                                                                    &ui.theme(),
                                                                    6.0,
                                                                ))
                                                                .bg(t.muted)
                                                                .items_center()
                                                                .gap(4.0),
                                                        )
                                                        .children(|ui| {
                                                            ui.icon(IconName::Clock)
                                                                .size(11.0)
                                                                .text_color(t.muted_foreground);
                                                            ui.text(&schedule)
                                                                .text_size(11.0)
                                                                .text_color(t.muted_foreground);
                                                        });
                                                        for permission in &manifest.permissions {
                                                            ui.container(
                                                                Style::row()
                                                                    .h(21.0)
                                                                    .px(7.0)
                                                                    .rounded(theme::radius(
                                                                        &ui.theme(),
                                                                        6.0,
                                                                    ))
                                                                    .bg(t.muted)
                                                                    .items_center(),
                                                            )
                                                            .children(|ui| {
                                                                ui.text(Self::permission_label(
                                                                    lang, permission,
                                                                ))
                                                                .text_size(11.0)
                                                                .text_color(t.muted_foreground);
                                                            });
                                                        }
                                                    });
                                            });
                                            ui.row().items_center().gap(10.0).children(|ui| {
                                                ui.container(
                                                    Style::row()
                                                        .h(22.0)
                                                        .px(8.0)
                                                        .rounded(theme::radius(&ui.theme(), 11.0))
                                                        .bg(status_bg)
                                                        .items_center(),
                                                )
                                                .children(|ui| {
                                                    ui.text(status)
                                                        .text_size(11.0)
                                                        .text_color(status_color);
                                                });
                                                ui.icon(IconName::ChevronRight)
                                                    .size(16.0)
                                                    .text_color(t.muted_foreground);
                                            });
                                        })
                                        .1;
                                    if response.clicked() {
                                        open_plugin = Some(manifest.id.clone());
                                    }
                                }
                            });
                    });
                });
        });

        if let Some(id) = open_plugin {
            self.plugin_selected = Some(id);
            self.plugin_detail_open = true;
            self.plugin_history_open = false;
            ui.request_repaint();
        }
        if open_history {
            self.plugin_history_open = true;
            self.plugin_detail_open = false;
            ui.request_repaint();
        }
        if download_template {
            self.download_plugin_template(ui);
        }
        if reload {
            self.reload_plugins();
            ui.request_repaint();
        }
        if open_folder {
            self.open_plugin_folder();
        }
    }

    /// Saves the bundled command-plugin template into the plugin folder and rescans.
    fn download_plugin_template(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let Some(dir) = self.plugin_dir.clone() else {
            return;
        };
        match plugins::write_template(&dir) {
            Ok(path) => {
                self.reload_plugins();
                ui.toast(
                    s.plugin_template_saved
                        .replace("{}", &path.display().to_string()),
                )
                .success()
                .icon(IconName::Check);
                ui.request_repaint();
            }
            Err(error) => {
                ui.toast(format!("{}{error}", s.plugin_template_failed))
                    .warning()
                    .icon(IconName::Alert);
            }
        }
    }

    /// The plugin detail page: a back bar, then one card with the plugin info, actions,
    /// configuration fields and the last result.
    fn plugin_detail_page(&mut self, ui: &mut Ui<'_>, manifest: &PluginManifest) {
        let s = self.strings();
        let t = ui.theme();
        let title_bar = ui.title_bar_insets();
        let installed = self.store.plugins.get(&manifest.id).cloned();
        let running = self.plugin_rx.as_ref().map(|(id, _, _)| id.clone());
        let mut back = false;
        let mut open_history = false;

        ui.column().w_fill().h_fill().children(|ui| {
            if title_bar.height > 0.0 {
                ui.container(Style::row().w_fill().h(title_bar.height))
                    .drag_window();
            }
            ui.column()
                .w_fill()
                .h_fill()
                .px(32.0)
                .pt(if title_bar.height > 0.0 { 6.0 } else { 22.0 })
                .pb(24.0)
                .gap(12.0)
                .children(|ui| {
                    ui.row()
                        .w_fill()
                        .items_center()
                        .justify_between()
                        .gap(8.0)
                        .children(|ui| {
                            ui.row().items_center().gap(8.0).children(|ui| {
                                if ui
                                    .button(s.plugin_back)
                                    .icon(IconName::ChevronLeft)
                                    .ghost()
                                    .small()
                                    .clicked()
                                {
                                    back = true;
                                }
                                ui.icon(IconName::ChevronRight)
                                    .size(12.0)
                                    .text_color(t.muted_foreground);
                                ui.text(manifest.name(self.lang()))
                                    .text_size(13.0)
                                    .text_color(t.muted_foreground);
                            });
                            if ui
                                .button(s.plugin_history)
                                .icon(IconName::History)
                                .outline()
                                .small()
                                .clicked()
                            {
                                open_history = true;
                            }
                        });
                    ui.container(
                        Style::column()
                            .w_fill()
                            .h_fill()
                            .rounded(theme::radius(&ui.theme(), 16.0))
                            .bg(t.surface)
                            .border(theme::border_width(&ui.theme(), 1.0), t.border.alpha(0.85)),
                    )
                    .children(|ui| {
                        self.plugin_detail(ui, manifest, installed, running.as_deref());
                    });
                });
        });

        if open_history {
            self.plugin_detail_open = false;
            self.plugin_history_open = true;
            ui.request_repaint();
        } else if back {
            self.plugin_detail_open = false;
            ui.request_repaint();
        }
    }

    /// The global run history: every manual and scheduled plugin run, newest first, with its
    /// status, trigger, time and expandable generated report.
    fn plugin_history_page(&mut self, ui: &mut Ui<'_>) {
        struct Entry {
            id: String,
            name: String,
            icon: String,
            record: plugins::RunRecord,
        }
        let s = self.strings();
        let lang = self.lang();
        let t = ui.theme();
        let title_bar = ui.title_bar_insets();
        let mut entries = Vec::new();
        for (id, config) in &self.store.plugins.configs {
            let manifest = self
                .plugin_catalog
                .iter()
                .find(|manifest| &manifest.id == id);
            let name =
                manifest.map_or_else(|| id.clone(), |manifest| manifest.name(lang).to_string());
            let icon = manifest.map_or_else(|| "🔌".to_string(), |manifest| manifest.icon.clone());
            for record in config.history.iter().rev() {
                entries.push(Entry {
                    id: id.clone(),
                    name: name.clone(),
                    icon: icon.clone(),
                    record: record.clone(),
                });
            }
        }
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.record.at));
        let expanded = self.plugin_history_expanded.clone();
        let mut toggle: Option<(String, i64)> = None;
        let mut back = false;

        ui.column().w_fill().h_fill().children(|ui| {
            if title_bar.height > 0.0 {
                ui.container(Style::row().w_fill().h(title_bar.height))
                    .drag_window();
            }
            ui.column()
                .w_fill()
                .h_fill()
                .px(32.0)
                .pt(if title_bar.height > 0.0 { 6.0 } else { 22.0 })
                .pb(24.0)
                .gap(12.0)
                .children(|ui| {
                    ui.row().w_fill().items_center().gap(8.0).children(|ui| {
                        if ui
                            .button(s.plugin_back)
                            .icon(IconName::ChevronLeft)
                            .ghost()
                            .small()
                            .clicked()
                        {
                            back = true;
                        }
                        ui.icon(IconName::ChevronRight)
                            .size(12.0)
                            .text_color(t.muted_foreground);
                        ui.text(s.plugin_history)
                            .text_size(13.0)
                            .text_color(t.muted_foreground);
                    });
                    ui.text(s.plugin_history).text_size(28.0).font_semibold();

                    if entries.is_empty() {
                        ui.container(
                            Style::column()
                                .w_fill()
                                .rounded(theme::radius(&ui.theme(), 14.0))
                                .bg(t.surface)
                                .border(theme::border_width(&ui.theme(), 1.0), t.border.alpha(0.85))
                                .p(28.0)
                                .gap(10.0)
                                .items_center(),
                        )
                        .children(|ui| {
                            ui.icon(IconName::History)
                                .size(24.0)
                                .text_color(t.muted_foreground);
                            ui.text(s.plugin_history_empty)
                                .text_size(13.0)
                                .muted()
                                .text_align(Align::Center);
                        });
                    } else {
                        ui.scroll().fill().children(|ui| {
                            ui.column()
                                .w_fill()
                                .gap(8.0)
                                .pr(4.0)
                                .pb(6.0)
                                .children(|ui| {
                                    for entry in entries {
                                        let key = (entry.id.clone(), entry.record.at);
                                        let is_expanded = expanded.as_ref() == Some(&key);
                                        let trigger = match entry.record.trigger {
                                            plugins::RunTrigger::Manual => s.plugin_trigger_manual,
                                            plugins::RunTrigger::Scheduled => {
                                                s.plugin_trigger_scheduled
                                            }
                                        };
                                        ui.container(
                                            Style::column()
                                                .w_fill()
                                                .p(14.0)
                                                .rounded(theme::radius(&ui.theme(), 12.0))
                                                .gap(8.0)
                                                .bg(t.surface)
                                                .border(
                                                    theme::border_width(&ui.theme(), 1.0),
                                                    t.border.alpha(0.85),
                                                ),
                                        )
                                        .children(|ui| {
                                            ui.row().w_fill().items_center().gap(10.0).children(
                                                |ui| {
                                                    ui.container(
                                                        Style::row()
                                                            .w(34.0)
                                                            .h(34.0)
                                                            .rounded(theme::radius(
                                                                &ui.theme(),
                                                                9.0,
                                                            ))
                                                            .bg(t.muted)
                                                            .items_center()
                                                            .justify_center(),
                                                    )
                                                    .children(|ui| {
                                                        ui.text(&entry.icon).text_size(17.0);
                                                    });
                                                    ui.column().w_fill().gap(2.0).children(|ui| {
                                                        ui.row()
                                                            .items_center()
                                                            .gap(6.0)
                                                            .flex_wrap()
                                                            .children(|ui| {
                                                                ui.text(&entry.name)
                                                                    .text_size(14.0)
                                                                    .font_semibold();
                                                                ui.container(
                                                                    Style::row()
                                                                        .h(18.0)
                                                                        .px(6.0)
                                                                        .rounded(theme::radius(
                                                                            &ui.theme(),
                                                                            6.0,
                                                                        ))
                                                                        .bg(t.muted)
                                                                        .items_center(),
                                                                )
                                                                .children(|ui| {
                                                                    ui.text(trigger)
                                                                        .text_size(10.5)
                                                                        .text_color(
                                                                            t.muted_foreground,
                                                                        );
                                                                });
                                                                ui.text(
                                                                    plugins::local_time_string(
                                                                        entry.record.at,
                                                                    ),
                                                                )
                                                                .text_size(11.0)
                                                                .muted();
                                                            });
                                                        ui.row().items_start().gap(6.0).children(
                                                            |ui| {
                                                                ui.icon(if entry.record.ok {
                                                                    IconName::Success
                                                                } else {
                                                                    IconName::Alert
                                                                })
                                                                .size(14.0)
                                                                .text_color(if entry.record.ok {
                                                                    t.success
                                                                } else {
                                                                    t.danger
                                                                });
                                                                ui.text(&entry.record.status)
                                                                    .text_size(12.5)
                                                                    .text_color(
                                                                        if entry.record.ok {
                                                                            t.success
                                                                        } else {
                                                                            t.danger
                                                                        },
                                                                    )
                                                                    .w_fill();
                                                            },
                                                        );
                                                    });
                                                },
                                            );
                                            if !entry.record.report.is_empty() {
                                                ui.row()
                                                    .w_fill()
                                                    .items_center()
                                                    .justify_between()
                                                    .children(|ui| {
                                                        ui.text(s.plugin_report_title)
                                                            .text_size(11.5)
                                                            .font_medium()
                                                            .text_color(settings_dim(&t));
                                                        if ui
                                                            .button(if is_expanded {
                                                                s.plugin_hide_report
                                                            } else {
                                                                s.plugin_show_report
                                                            })
                                                            .ghost()
                                                            .small()
                                                            .clicked()
                                                        {
                                                            toggle = Some(key.clone());
                                                        }
                                                    });
                                                if is_expanded {
                                                    ui.container(
                                                        Style::column()
                                                            .w_fill()
                                                            .rounded(theme::radius(
                                                                &ui.theme(),
                                                                10.0,
                                                            ))
                                                            .bg(settings_group_bg(&t))
                                                            .p(12.0),
                                                    )
                                                    .children(|ui| {
                                                        ui.text(&entry.record.report)
                                                            .text_size(12.5)
                                                            .selectable();
                                                    });
                                                }
                                            }
                                        });
                                    }
                                });
                        });
                    }
                });
        });

        if back {
            self.plugin_history_open = false;
            self.plugin_detail_open = false;
            ui.request_repaint();
        }
        if let Some(key) = toggle {
            self.plugin_history_expanded = if expanded.as_ref() == Some(&key) {
                None
            } else {
                Some(key)
            };
            ui.request_repaint();
        }
    }

    /// The right side of the marketplace: hero, actions, settings form and last result.
    fn plugin_detail(
        &mut self,
        ui: &mut Ui<'_>,
        manifest: &PluginManifest,
        installed: Option<PluginConfig>,
        running: Option<&str>,
    ) {
        let s = self.strings();
        let lang = self.lang();
        let t = ui.theme();
        let id = manifest.id.clone();
        let is_running = running == Some(id.as_str());
        let mut config = installed.clone();
        let mut install = false;
        let mut uninstall = false;
        let mut run = false;
        let mut changed = false;

        // Hero header: icon tile, title, meta, description and permissions.
        ui.column()
            .w_fill()
            .px(20.0)
            .pt(18.0)
            .pb(14.0)
            .gap(10.0)
            .children(|ui| {
                ui.row().w_fill().items_center().gap(12.0).children(|ui| {
                    ui.container(
                        Style::row()
                            .w(50.0)
                            .h(50.0)
                            .rounded(theme::radius(&ui.theme(), 14.0))
                            .bg(t.muted.mix(t.accent, if t.is_dark() { 0.16 } else { 0.09 }))
                            .items_center()
                            .justify_center(),
                    )
                    .children(|ui| {
                        ui.text(&manifest.icon).text_size(25.0);
                    });
                    ui.column().w_fill().gap(3.0).children(|ui| {
                        ui.row().items_center().gap(8.0).children(|ui| {
                            ui.text(manifest.name(lang)).text_size(20.0).font_semibold();
                            ui.container(
                                Style::row()
                                    .h(20.0)
                                    .px(7.0)
                                    .rounded(theme::radius(&ui.theme(), 6.0))
                                    .bg(t.muted)
                                    .items_center(),
                            )
                            .children(|ui| {
                                ui.text(if manifest.bundled {
                                    s.plugin_builtin
                                } else {
                                    s.plugin_external
                                })
                                .text_size(11.0)
                                .text_color(t.muted_foreground);
                            });
                        });
                        let author = if manifest.author.is_empty() {
                            String::new()
                        } else {
                            format!(" · {}", manifest.author)
                        };
                        ui.text(format!("v{}{author}", manifest.version))
                            .text_size(12.0)
                            .muted();
                    });
                });
                ui.text(manifest.description(lang))
                    .text_size(13.0)
                    .text_color(t.muted_foreground);

                // Schedule and permissions as quiet chips.
                let schedule = match &manifest.trigger {
                    plugins::PluginTrigger::Manual => s.plugin_manual.to_string(),
                    plugins::PluginTrigger::Daily { time } => {
                        let shown = config
                            .as_ref()
                            .and_then(|config| config.settings.get("daily_time"))
                            .filter(|text| !text.trim().is_empty())
                            .map_or(time.as_str(), String::as_str);
                        s.plugin_daily.replace("{}", shown)
                    }
                };
                ui.row()
                    .w_fill()
                    .flex_wrap()
                    .items_center()
                    .gap_x(6.0)
                    .gap_y(6.0)
                    .children(|ui| {
                        ui.container(
                            Style::row()
                                .h(22.0)
                                .px(8.0)
                                .rounded(theme::radius(&ui.theme(), 7.0))
                                .bg(t.muted)
                                .items_center()
                                .gap(5.0),
                        )
                        .children(|ui| {
                            ui.icon(IconName::Clock)
                                .size(12.0)
                                .text_color(t.muted_foreground);
                            ui.text(schedule)
                                .text_size(11.5)
                                .text_color(t.muted_foreground);
                        });
                        for permission in &manifest.permissions {
                            ui.container(
                                Style::row()
                                    .h(22.0)
                                    .px(8.0)
                                    .rounded(theme::radius(&ui.theme(), 7.0))
                                    .bg(t.muted)
                                    .items_center(),
                            )
                            .children(|ui| {
                                ui.text(Self::permission_label(lang, permission))
                                    .text_size(11.5)
                                    .text_color(t.muted_foreground);
                            });
                        }
                    });

                // Actions.
                ui.row().w_fill().items_center().gap(8.0).children(|ui| {
                    if config.is_some() {
                        if ui
                            .button(if is_running {
                                s.plugin_running
                            } else {
                                s.plugin_run
                            })
                            .icon(IconName::Play)
                            .primary()
                            .small()
                            .loading(is_running)
                            .disabled(is_running || running.is_some())
                            .clicked()
                        {
                            run = true;
                        }
                        let enabled = config.as_ref().is_some_and(|config| config.enabled);
                        if ui
                            .button(if enabled {
                                s.plugin_disable
                            } else {
                                s.plugin_enable
                            })
                            .icon(IconName::Power)
                            .outline()
                            .small()
                            .clicked()
                            && let Some(config) = config.as_mut()
                        {
                            config.enabled = !config.enabled;
                            changed = true;
                        }
                        if ui
                            .button(s.plugin_uninstall)
                            .icon(IconName::Trash)
                            .outline()
                            .small()
                            .clicked()
                        {
                            uninstall = true;
                        }
                    } else if ui
                        .button(s.plugin_install)
                        .icon(IconName::Plus)
                        .primary()
                        .small()
                        .clicked()
                    {
                        install = true;
                    }
                });
            });
        ui.container(Style::default().w_fill().h(1.0).bg(t.border.alpha(0.7)));

        // Scrollable body: settings form and last result.
        ui.scroll().fill().children(|ui| {
            ui.column()
                .w_fill()
                .px(20.0)
                .pt(14.0)
                .pb(18.0)
                .pr(14.0)
                .gap(14.0)
                .children(|ui| {
                    let Some(config) = config.as_mut() else {
                        ui.container(
                            Style::column()
                                .w_fill()
                                .rounded(theme::radius(&ui.theme(), 12.0))
                                .bg(settings_group_bg(&t))
                                .p(16.0)
                                .gap(8.0),
                        )
                        .children(|ui| {
                            ui.row().items_center().gap(8.0).children(|ui| {
                                ui.icon(IconName::Plug)
                                    .size(16.0)
                                    .text_color(t.muted_foreground);
                                ui.text(s.plugin_install_first)
                                    .text_size(13.0)
                                    .text_color(t.muted_foreground);
                            });
                        });
                        return;
                    };

                    let before = config.settings.clone();
                    if !manifest.settings.is_empty() {
                        ui.text(s.plugin_settings)
                            .text_size(12.0)
                            .text_color(settings_dim(&t));
                        ui.container(
                            Style::column()
                                .w_fill()
                                .rounded(theme::radius(&ui.theme(), 12.0))
                                .bg(settings_group_bg(&t)),
                        )
                        .children(|ui| {
                            let mut first = true;
                            for field in &manifest.settings {
                                if !field.visible(&config.settings) {
                                    continue;
                                }
                                if !first {
                                    settings_divider(ui);
                                }
                                first = false;
                                ui.column()
                                    .w_fill()
                                    .gap(3.0)
                                    .px(SETTINGS_INSET)
                                    .py(11.0)
                                    .children(|ui| {
                                        ui.text(field.label(lang)).text_size(13.0);
                                        if !field.description(lang).is_empty() {
                                            ui.text(field.description(lang))
                                                .text_size(12.0)
                                                .text_color(settings_dim(&t));
                                        }
                                        let value = config
                                            .settings
                                            .entry(field.key.clone())
                                            .or_insert_with(|| field.default.clone());
                                        match field.kind {
                                            plugins::FieldKind::Text
                                            | plugins::FieldKind::Secret
                                            | plugins::FieldKind::Time => {
                                                let placeholder = if field.placeholder.is_empty() {
                                                    &field.default
                                                } else {
                                                    &field.placeholder
                                                };
                                                let mut input = ui
                                                    .text_input(value)
                                                    .aria_label(field.label(lang))
                                                    .placeholder(placeholder);
                                                if field.kind == plugins::FieldKind::Time {
                                                    input = input.w(150.0);
                                                } else {
                                                    input = input.w_fill();
                                                }
                                                if field.kind == plugins::FieldKind::Secret {
                                                    input = input.password();
                                                }
                                                input.response();
                                            }
                                            plugins::FieldKind::Choice => {
                                                ui.row().w_fill().pt(3.0).children(|ui| {
                                                    let _ = ui
                                                        .segmented(value)
                                                        .small()
                                                        .aria_label(field.label(lang))
                                                        .children(|group| {
                                                            for option in &field.options {
                                                                group.item(
                                                                    option.value.clone(),
                                                                    option.label(lang),
                                                                );
                                                            }
                                                        });
                                                });
                                            }
                                        }
                                    });
                            }
                        });
                    }
                    if config.settings != before {
                        changed = true;
                    }

                    // Last run and generated report.
                    ui.text(s.plugin_last_run)
                        .text_size(12.0)
                        .text_color(settings_dim(&t));
                    if config.last_status.is_empty() {
                        ui.container(
                            Style::row()
                                .w_fill()
                                .rounded(theme::radius(&ui.theme(), 12.0))
                                .bg(settings_group_bg(&t))
                                .px(14.0)
                                .py(12.0)
                                .items_center()
                                .gap(8.0),
                        )
                        .children(|ui| {
                            ui.icon(IconName::Clock)
                                .size(14.0)
                                .text_color(t.muted_foreground);
                            ui.text(s.plugin_never_run).text_size(12.5).muted();
                        });
                    } else {
                        ui.container(
                            Style::column()
                                .w_fill()
                                .rounded(theme::radius(&ui.theme(), 12.0))
                                .bg(settings_group_bg(&t))
                                .p(14.0)
                                .gap(10.0),
                        )
                        .children(|ui| {
                            ui.row().w_fill().items_start().gap(9.0).children(|ui| {
                                ui.container(
                                    Style::row()
                                        .w(26.0)
                                        .h(26.0)
                                        .rounded(theme::radius(&ui.theme(), 13.0))
                                        .bg(if config.last_ok {
                                            t.success.alpha(if t.is_dark() { 0.2 } else { 0.12 })
                                        } else {
                                            t.danger.alpha(if t.is_dark() { 0.2 } else { 0.12 })
                                        })
                                        .items_center()
                                        .justify_center(),
                                )
                                .children(|ui| {
                                    ui.icon(if config.last_ok {
                                        IconName::Success
                                    } else {
                                        IconName::Alert
                                    })
                                    .size(14.0)
                                    .text_color(if config.last_ok { t.success } else { t.danger });
                                });
                                ui.text(&config.last_status)
                                    .text_size(12.5)
                                    .text_color(if config.last_ok { t.success } else { t.danger })
                                    .w_fill()
                                    .mt(3.0);
                            });
                            if !config.last_report.is_empty() {
                                ui.column().w_fill().gap(6.0).children(|ui| {
                                    ui.text(s.plugin_report_title)
                                        .text_size(11.5)
                                        .font_medium()
                                        .text_color(settings_dim(&t));
                                    ui.container(
                                        Style::column()
                                            .w_fill()
                                            .rounded(theme::radius(&ui.theme(), 10.0))
                                            .bg(t.surface)
                                            .border(theme::border_width(&ui.theme(), 1.0), t.border)
                                            .p(12.0),
                                    )
                                    .children(|ui| {
                                        ui.text(&config.last_report).text_size(12.5).selectable();
                                    });
                                });
                            }
                        });
                    }
                });
        });

        if install {
            self.store.plugins.install(manifest);
            self.persist();
            ui.request_repaint();
        } else if uninstall {
            self.store.plugins.remove(&id);
            self.persist();
            ui.request_repaint();
        } else if changed
            && let Some(config) = config
            && self.store.plugins.configs.contains_key(&id)
        {
            self.store.plugins.configs.insert(id.clone(), config);
            self.persist();
            ui.request_repaint();
        } else if run {
            self.start_plugin_run(ui, manifest, plugins::RunTrigger::Manual);
        }
    }
}

impl App for Tock {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        // Settings and the desktop pet live in windows of their own; the rest draw the app.
        if ui.window() == Tock::pet_window() {
            self.ui_pet(ui);
            return;
        }
        if ui.window() == Tock::settings_window() {
            self.ui_settings(ui);
            return;
        }
        if self.style_pending {
            self.style_pending = false;
            self.apply_window_style(ui);
        }
        if let Some(position) = ui.window_position() {
            self.window_position = Some(position);
        }
        if !ui.window_maximized() {
            self.window_size = Some(ui.window_size());
        }
        self.poll_ai_test();
        self.poll_plugin_run(ui);
        self.poll_plugin_schedule(ui);
        self.refresh_day(ui);
        self.handle_commands(ui);

        let wallpaper_pack = self.active_theme_pack().cloned();
        let dark = ui.theme().is_dark();
        let mut look = Look::new(&self.store.settings.style, dark);
        look.layout = self.effective_layout();
        let wallpaper_time = if ui.theme().motion > 0.0 {
            self.theme_clock.elapsed().as_secs_f32()
        } else {
            0.0
        };
        let page = self.effective_page();
        let sidebar_target = if look.sidebar == SidebarMode::Full {
            1.0
        } else {
            0.0
        };
        let sidebar_open = ui.animate_with(
            "sidebar-open",
            sidebar_target,
            Motion::new(0.22).cubic_bezier(0.2, 0.0, 0.0, 1.0),
        );
        let title_bar = ui.title_bar_insets();
        let page_has_sidebar = self.market_open || page == Page::List;
        let button_islands = look.islands() && page_has_sidebar;
        let button_inset = if button_islands {
            look.island_pad()
        } else {
            0.0
        };
        // With floating islands the window corner belongs to the backdrop, so the macOS
        // window buttons move by the island inset to sit inside the leftmost island.
        #[cfg(target_os = "macos")]
        if title_bar.height > 0.0 {
            crate::mac_window::place_window_buttons(button_inset, button_inset);
            self.button_inset = button_inset;
            // Read the buttons' new right edge so the sidebar toggle follows them, whatever
            // their inset is this frame.
            if let Some(right) = crate::mac_window::titlebar_buttons_right() {
                self.title_left = right + 8.0;
            }
        }
        ui.container(Style::stack().fill()).children(|ui| {
            self.backdrop(ui, look, wallpaper_pack.as_ref(), wallpaper_time);
            if self.market_open {
                if look.islands() {
                    self.island_shell(ui, look, sidebar_open);
                } else {
                    self.flat_shell(ui, look, sidebar_open);
                }
            } else {
                match page {
                    Page::Board => self.board_view(ui, look),
                    Page::List => {
                        if look.islands() {
                            self.island_shell(ui, look, sidebar_open);
                        } else {
                            self.flat_shell(ui, look, sidebar_open);
                        }
                    }
                }
            }
            // A window-wide drag strip over the integrated title bar keeps every shell and
            // layout draggable, including the top padding of floating islands.
            if title_bar.height > 0.0 {
                let (win_w, _) = ui.window_size();
                ui.container(
                    Style::default()
                        .absolute()
                        .top(0.0)
                        .left(0.0)
                        .w(win_w)
                        .h(title_bar.height),
                )
                .drag_window();
            }
            // The sidebar toggle sits just past the window buttons like Winc's titlebar control.
            // It is drawn after the drag strip so the strip does not swallow its clicks.
            if title_bar.height > 0.0 && page_has_sidebar {
                let off = if button_islands { button_inset } else { 0.0 };
                let toggle_h = ui.theme().control_height_sm;
                let top = off + ((title_bar.height - toggle_h) / 2.0).max(0.0);
                ui.container(Style::default().absolute().top(top).left(self.title_left))
                    .children(|ui| self.sidebar_toggle(ui));
            }
        });

        self.task_sheet(ui);
        self.project_dialog_ui(ui);
        self.confirm_dialogs(ui);
        self.command_palette(ui);
        self.show_plugin_notices(ui);
        self.poll_pet_reminder(ui);
        self.ensure_pet_window(ui);
    }

    /// Closing the main window closes it; `update` then decides whether to stay in the tray
    /// or quit. On macOS Cmd+Q and the Dock's Quit ask this for every window and then exit,
    /// so they always quit, whatever the close button is set to.
    fn close_requested(&mut self, _window: Window) -> bool {
        self.persist();
        true
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        self.waker = Some(app.waker());
        // The pet is closed as soon as it is switched off (or when this platform has none).
        if !self.store.settings.pet.enabled && app.windows().contains(&Self::pet_window()) {
            app.close_window(Self::pet_window());
        }
        // Install the tray icon once, and keep its menu in the interface language.
        if !self.tray_tried {
            self.tray_tried = true;
            let waker = app.waker();
            self.tray = tray::install(self.store.settings.lang, move || waker.wake());
            self.tray_lang = Some(self.store.settings.lang);
        } else if self.tray_lang != Some(self.store.settings.lang) {
            tray::set_language(self.store.settings.lang);
            self.tray_lang = Some(self.store.settings.lang);
        }

        let mut show = app.reopened();
        let mut quit = false;
        if let Some(tray) = &self.tray {
            while let Some(command) = tray.try_recv() {
                match command {
                    TrayCommand::Show => show = true,
                    TrayCommand::Quit => quit = true,
                }
            }
        }
        if quit {
            self.persist();
            app.quit();
            return;
        }

        let has_main = app.windows().contains(&Window::MAIN);
        let first = !self.started;
        self.started = true;
        let open_main = first || (show && !has_main);
        if open_main {
            self.style_pending = true;
            app.open_window(
                Window::MAIN,
                window_options(
                    &self.store,
                    &self.themes,
                    self.window_position,
                    self.window_size,
                ),
            );
        } else if show && has_main {
            app.focus_window(Window::MAIN);
        }

        if !has_main && !open_main {
            // The settings window is independent of the main one, but the app has nothing to
            // show without it: closing the main window closes settings too. Then stay in the
            // tray when that is the chosen close action and a tray is available, otherwise
            // quit.
            if app.windows().contains(&Self::settings_window()) {
                app.close_window(Self::settings_window());
            }
            if self.store.settings.close_action == CloseAction::Quit || self.tray.is_none() {
                app.quit();
            }
        }
    }
}

// ----- Pieces shared by the views ---------------------------------------------------------

/// A small heading above a group of controls.
fn section_label(ui: &mut Ui<'_>, text: &str) {
    ui.row().px(10.0).pb(4.0).children(|ui| {
        ui.text(text)
            .text_size(11.0)
            .font_semibold()
            .muted()
            .letter_spacing(0.6);
    });
}

/// The label of a group of controls in a dialog.
fn block_label(ui: &mut Ui<'_>, text: &str) {
    ui.text(text).text_size(12.0).font_semibold().muted();
}

fn priority_color(priority: Priority, t: &Theme) -> Color {
    match priority {
        Priority::High => t.danger,
        Priority::Medium => t.warning,
        Priority::Low => theme::accent_ink(t),
        Priority::None => t.muted_foreground,
    }
}

/// A duration in the task sheet's summary, such as `45 分钟` or `45 min`.
fn duration_text(lang: Lang, minutes: u16) -> String {
    match lang {
        Lang::Zh => format!("{minutes} 分钟"),
        Lang::En => format!("{minutes} min"),
    }
}

/// The Monday of next week, used by the "next Monday" shortcut in the editor.
fn next_monday(today: Date) -> Date {
    today.add_days(i64::from(7 - today.weekday()))
}

/// The first line of a note, shortened for the preview under a task title.
fn note_preview(notes: &str) -> String {
    let line = notes
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    if line.chars().count() > 96 {
        line.chars().take(96).collect::<String>() + "…"
    } else {
        line.to_string()
    }
}

/// A crisp, antialiased dot bitmap in `color`, used as a button icon to show a project's color.
fn dot_bitmap(color: Color, side: u32) -> Bitmap {
    let side_len = side as usize;
    let mut rgba = vec![0u8; side_len * side_len * 4];
    let radius = side as f32 * 0.31;
    let center = side as f32 / 2.0;
    let r = (color.r * 255.0).round() as u8;
    let g = (color.g * 255.0).round() as u8;
    let b = (color.b * 255.0).round() as u8;
    for y in 0..side_len {
        for x in 0..side_len {
            let mut covered = 0u32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let px = x as f32 + (sx as f32 + 0.5) / 4.0 - center;
                    let py = y as f32 + (sy as f32 + 0.5) / 4.0 - center;
                    if px * px + py * py <= radius * radius {
                        covered += 1;
                    }
                }
            }
            let alpha = (covered as f32 / 16.0 * color.a * 255.0).round() as u8;
            let at = (y * side_len + x) * 4;
            rgba[at] = r;
            rgba[at + 1] = g;
            rgba[at + 2] = b;
            rgba[at + 3] = alpha;
        }
    }
    Bitmap::from_rgba(side, side, rgba).unwrap_or_else(|| {
        Bitmap::from_rgba(1, 1, vec![0, 0, 0, 0]).expect("a transparent pixel always fits")
    })
}

/// A navigation row in the sidebar: icon, label and a count.
fn nav_row(
    ui: &mut Ui<'_>,
    look: Look,
    selected: bool,
    icon: IconName,
    label: &str,
    count: usize,
) -> Response {
    sidebar_row(ui, look, selected, icon, None, label, count)
}

/// A project row in the sidebar: color dot, name and count.
fn project_row(
    ui: &mut Ui<'_>,
    look: Look,
    selected: bool,
    name: &str,
    color: Color,
    count: usize,
) -> Response {
    sidebar_row(
        ui,
        look,
        selected,
        IconName::Inbox,
        Some(color),
        name,
        count,
    )
}

/// One sidebar row; project rows show a color dot instead of an icon.
fn sidebar_row(
    ui: &mut Ui<'_>,
    look: Look,
    selected: bool,
    icon: IconName,
    dot: Option<Color>,
    label: &str,
    count: usize,
) -> Response {
    let t = ui.theme();
    let ns = style::nav_style(look, &t);
    let dense = look.skin == UiSkin::DenseNight;
    let mut row = ui.container(
        Style::row()
            .w_fill()
            .h(ns.height)
            .items_center()
            .gap(if dense { 8.0 } else { 10.0 })
            .px(if dense { 8.0 } else { 10.0 })
            .rounded(ns.radius),
    );
    row = if selected {
        let bg = ns
            .bg
            .unwrap_or_else(|| t.accent.alpha(if t.is_dark() { 0.2 } else { 0.11 }));
        let mut st = row.bg(bg);
        if dense || matches!(look.skin, UiSkin::Glass | UiSkin::Nocturne) {
            st = st.border(
                theme::border_width(&t, 1.0),
                t.accent.alpha(if t.is_dark() { 0.28 } else { 0.2 }),
            );
        }
        st
    } else {
        row.hover(|style| style.bg(t.muted.mix(t.background, if dense { 0.65 } else { 0.2 })))
    };
    let label_color = if selected {
        ns.label
    } else {
        t.foreground.alpha(if dense { 0.8 } else { 0.84 })
    };
    let icon_color = if selected {
        ns.accent
    } else {
        t.muted_foreground
    };
    let count_color = if selected {
        ns.accent
    } else {
        t.muted_foreground
    };
    row.children_with_response(|ui| {
        if selected && ns.bar {
            ui.container(Style::default().w(3.0).h(16.0).rounded(2.0).bg(ns.accent));
        }
        match dot {
            Some(color) => {
                ui.canvas(17.0, 18.0).paint(move |p| {
                    p.rounded(Rect::new(5.0, 5.5, 7.0, 7.0), 3.5, color);
                });
            }
            None => {
                ui.icon(icon)
                    .size(if dense { 15.0 } else { 17.0 })
                    .text_color(icon_color);
            }
        }
        ui.text(label)
            .text_size(if dense { 13.0 } else { 14.0 })
            .text_color(label_color)
            .when(selected, |text| text.font_semibold())
            .w_fill()
            .truncate();
        if count > 0 {
            ui.text(count)
                .text_size(12.0)
                .tabular_nums(true)
                .text_color(count_color);
        }
    })
    .1
}

// ----- Command palette ---------------------------------------------------------------------

impl Tock {
    fn open_palette(&mut self, ui: &mut Ui<'_>) {
        self.palette_open = true;
        self.palette_query.clear();
        self.palette_index = 0;
        self.palette_focus_pending = true;
        ui.open_dialog("palette");
        ui.request_repaint();
    }

    fn close_palette(&mut self, ui: &mut Ui<'_>) {
        if self.palette_open {
            self.palette_open = false;
            self.palette_focus_pending = false;
            ui.close_dialog("palette");
        }
    }

    /// The commands, views, projects, presets and tasks matching the palette query.
    fn palette_items(&self, query: &str) -> Vec<PaletteItem> {
        let s = self.strings();
        let lang = self.lang();
        let mut items = vec![
            PaletteItem {
                label: s.palette_new_task.to_string(),
                hint: "new task create add sheet".into(),
                tag: s.palette_tag_command.to_string(),
                icon: IconName::Plus,
                action: PaletteAction::NewTask,
            },
            PaletteItem {
                label: s.palette_toggle_appearance.to_string(),
                hint: "appearance dark light theme mode".into(),
                tag: s.palette_tag_command.to_string(),
                icon: IconName::Contrast,
                action: PaletteAction::CycleAppearance,
            },
            PaletteItem {
                label: s.palette_settings.to_string(),
                hint: "settings preferences options".into(),
                tag: s.palette_tag_command.to_string(),
                icon: IconName::Gear,
                action: PaletteAction::OpenSettings,
            },
        ];
        for (view, label, icon) in [
            (View::All, s.view_all, IconName::Inbox),
            (View::Today, s.view_today, IconName::Sun),
            (View::Upcoming, s.view_upcoming, IconName::Calendar),
            (View::Completed, s.view_completed, IconName::Success),
            (View::Projects, s.view_projects, IconName::Folders),
        ] {
            items.push(PaletteItem {
                label: label.to_string(),
                hint: "view navigate go".into(),
                tag: s.palette_tag_view.to_string(),
                icon,
                action: PaletteAction::View(view),
            });
        }
        for project in &self.store.projects {
            items.push(PaletteItem {
                label: format!("{} · {}", s.palette_project_prefix, project.name),
                hint: format!("project {} go", project.name),
                tag: s.palette_tag_project.to_string(),
                icon: IconName::Folder,
                action: PaletteAction::View(View::Project(project.id)),
            });
        }
        for preset in StylePreset::CURATED {
            let name = i18n::preset_name(lang, preset);
            items.push(PaletteItem {
                label: format!("{} {}", s.palette_style_prefix, name),
                hint: format!("style preset look theme {}", preset.key()),
                tag: s.palette_tag_style.to_string(),
                icon: IconName::Palette,
                action: PaletteAction::ApplyPreset(preset),
            });
        }
        for done_pass in [false, true] {
            for task in self
                .store
                .tasks
                .iter()
                .filter(|task| task.done == done_pass)
            {
                let project = self.store.project_name(task.project);
                items.push(PaletteItem {
                    label: task.title.clone(),
                    hint: format!("task project {project} {}", task.notes),
                    tag: project.to_string(),
                    icon: if task.done {
                        IconName::Success
                    } else {
                        IconName::Checklist
                    },
                    action: PaletteAction::OpenTask(task.id),
                });
            }
        }
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return items.into_iter().take(12).collect();
        }
        let tokens: Vec<&str> = query.split_whitespace().collect();
        items
            .into_iter()
            .filter(|item| {
                let haystack = format!("{} {}", item.label, item.hint).to_lowercase();
                tokens.iter().all(|token| haystack.contains(token))
            })
            .take(8)
            .collect()
    }

    fn run_palette_action(&mut self, ui: &mut Ui<'_>, action: PaletteAction) {
        match action {
            PaletteAction::NewTask => self.open_new_task(ui),
            PaletteAction::CycleAppearance => self.cycle_appearance(ui),
            PaletteAction::OpenSettings => self.open_settings(ui),
            PaletteAction::View(view) => self.select_view(ui, view),
            PaletteAction::OpenTask(id) => {
                self.selected_task = Some(id);
                self.open_existing(ui, id);
            }
            PaletteAction::ApplyPreset(preset) => {
                style::apply_preset(&mut self.store.settings, preset);
                self.apply_themes(ui);
                self.persist();
                ui.request_repaint();
            }
        }
    }

    fn command_palette(&mut self, ui: &mut Ui<'_>) {
        if !self.palette_open {
            return;
        }
        let s = self.strings();
        let mut chosen: Option<PaletteAction> = None;
        let mut run: Option<PaletteAction> = None;
        let _ = ui.dialog("palette").title(s.palette_title).children(|ui| {
            ui.column().w_fill().gap(10.0).children(|ui| {
                let before = self.palette_query.clone();
                let input = ui
                    .text_input(&mut self.palette_query)
                    .placeholder(s.palette_placeholder)
                    .aria_label(s.palette_placeholder)
                    .icon(IconName::Search)
                    .w_fill()
                    .response();
                if self.palette_focus_pending {
                    ui.focus(&input);
                    self.palette_focus_pending = false;
                }
                if self.palette_query != before {
                    self.palette_index = 0;
                }
                let query = self.palette_query.clone();
                let items = self.palette_items(&query);
                if items.is_empty() {
                    ui.container(
                        Style::row()
                            .w_fill()
                            .h(48.0)
                            .items_center()
                            .justify_center(),
                    )
                    .children(|ui| {
                        ui.text(s.palette_no_results).text_size(13.0).muted();
                    });
                    return;
                }
                if self.palette_index >= items.len() {
                    self.palette_index = 0;
                }
                let keys = &ui.input().keys;
                if keys.contains(&Key::Down) {
                    self.palette_index = (self.palette_index + 1) % items.len();
                }
                if keys.contains(&Key::Up) {
                    self.palette_index = (self.palette_index + items.len() - 1) % items.len();
                }
                if keys.contains(&Key::Enter) {
                    run = items
                        .get(self.palette_index)
                        .map(|item| item.action.clone());
                }
                let active = self.palette_index;
                ui.column().w_fill().gap(2.0).children(|ui| {
                    for (index, item) in items.iter().enumerate() {
                        let selected = index == active;
                        let row = palette_row(ui, item, selected);
                        if selected {
                            ui.scroll_into_view(&row);
                        }
                        if row.clicked()
                            || ui.key_pressed_on(&row, Key::Enter)
                            || ui.key_pressed_on(&row, Key::Space)
                        {
                            chosen = Some(item.action.clone());
                        }
                    }
                });
            });
        });
        if let Some(action) = chosen.or(run) {
            self.close_palette(ui);
            self.run_palette_action(ui, action);
        } else if ui.dialog_dismissed("palette") || !ui.is_dialog_open("palette") {
            self.palette_open = false;
            self.palette_focus_pending = false;
        }
    }
}

/// One command palette result: a full-width, left-aligned row with an icon, its label and a
/// dim category/project tag on the right. Painted on a canvas so the row stays accessible as
/// a button while keeping its content left-aligned.
fn palette_row(ui: &mut Ui<'_>, item: &PaletteItem, selected: bool) -> Response {
    let label = item.label.clone();
    let tag = item.tag.clone();
    let icon = item.icon;
    ui.canvas(Sizing::FILL, 34.0)
        .focusable()
        .keys(&[Key::Enter, Key::Space])
        .aria_role(cpui::accesskit::Role::Button)
        .aria_label(label.clone())
        .paint(move |p| {
            let t = *p.theme();
            let dark = t.is_dark();
            let (w, h) = p.size();
            let response = p.response();
            let hovered = response.hovered() || response.focused();
            let radius = theme::radius(&t, 8.0).clamp(5.0, 12.0);
            let full = Rect::new(0.0, 0.0, w, h);
            let accent = theme::accent_ink(&t);
            if selected {
                let fill = accent.alpha(if dark { 0.24 } else { 0.12 });
                let edge = accent.alpha(if dark { 0.4 } else { 0.26 });
                p.rounded(full, radius, edge);
                p.rounded(full.inset(1.0, 1.0), (radius - 1.0).max(0.0), fill);
            } else if hovered {
                p.rounded(
                    full,
                    radius,
                    t.muted.mix(t.surface, if dark { 0.35 } else { 0.55 }),
                );
            }
            let icon_size = 16.0;
            let left = 10.0;
            p.icon(
                icon,
                Rect::new(left, (h - icon_size) / 2.0, icon_size, icon_size),
                if selected { accent } else { t.muted_foreground },
            );
            let label_font = Font::ui(13.0).weight(if selected {
                cpui::FontWeight::MEDIUM
            } else {
                cpui::FontWeight::NORMAL
            });
            let label_color = if selected {
                t.foreground
            } else {
                t.foreground.alpha(0.92)
            };
            let tag_font = Font::ui(11.5);
            let right = 10.0;
            let tag_gap = if tag.is_empty() { 0.0 } else { 12.0 };
            let tag_w = if tag.is_empty() {
                0.0
            } else {
                p.measure(tag_font, &tag)
            };
            let text_x = left + icon_size + 9.0;
            let max_label = (w - text_x - right - tag_w - tag_gap - 2.0).max(0.0);
            let shown = fit_text(p, label_font, &label, max_label);
            p.text(
                label_font,
                (text_x, ((h - 18.0) / 2.0).round()),
                &shown,
                label_color,
            );
            if !tag.is_empty() {
                p.text(
                    tag_font,
                    (w - right - tag_w, ((h - 16.0) / 2.0).round()),
                    &tag,
                    if selected {
                        accent.alpha(0.85)
                    } else {
                        t.muted_foreground.alpha(0.75)
                    },
                );
            }
        })
}

/// Shortens `text` with an ellipsis until it fits `max_w` in `font`.
fn fit_text(p: &cpui::Painter<'_>, font: Font, text: &str, max_w: f32) -> String {
    if max_w <= 0.0 {
        return String::new();
    }
    if p.measure(font, text) <= max_w {
        return text.to_string();
    }
    let ellipsis = "…";
    let ew = p.measure(font, ellipsis);
    if ew > max_w {
        return String::new();
    }
    let mut out = String::new();
    let mut width = 0.0;
    for ch in text.chars() {
        let mut buf = [0u8; 4];
        let piece = ch.encode_utf8(&mut buf);
        let cw = p.measure(font, piece);
        if width + cw + ew > max_w {
            break;
        }
        out.push(ch);
        width += cw;
    }
    out.push_str(ellipsis);
    out
}

// ----- Style shells and backdrop ----------------------------------------------------------

impl Tock {
    fn look(&self, ui: &Ui<'_>) -> Look {
        let mut look = Look::new(&self.store.settings.style, ui.theme().is_dark());
        look.layout = self.effective_layout();
        look
    }

    /// The page shown this frame: search results and the marketplace temporarily use the
    /// task-list shell with the saved list layout.
    fn effective_page(&self) -> Page {
        if self.market_open || self.is_searching() {
            Page::List
        } else {
            self.store.settings.style.page
        }
    }

    /// The list layout used this frame (only meaningful on the task-list page).
    fn effective_layout(&self) -> Layout {
        if self.effective_page() == Page::List {
            self.store.settings.style.layout
        } else {
            Layout::List
        }
    }

    /// The main pane inside the shell: the marketplace when open, otherwise the task view.
    fn shell_main(&mut self, ui: &mut Ui<'_>, _look: Look) {
        if self.market_open {
            self.market_view(ui);
        } else {
            self.main_view(ui);
        }
    }

    /// The classic flat shell: sidebar and the main view.
    fn flat_shell(&mut self, ui: &mut Ui<'_>, look: Look, sidebar_open: f32) {
        ui.row().fill().items_stretch().children(|ui| {
            if (look.sidebar_width() * sidebar_open).round() > 0.0 {
                self.sidebar(ui, look, false, sidebar_open);
                ui.vertical_separator();
            }
            self.shell_main(ui, look);
        });
    }

    /// Floating rounded islands over the window backdrop, inset by the island padding. The
    /// macOS window buttons are moved by the same inset (see `mac_window`) so that they sit
    /// inside the leftmost island instead of over the backdrop.
    fn island_shell(&mut self, ui: &mut Ui<'_>, look: Look, sidebar_open: f32) {
        let t = ui.theme();
        let pad = look.island_pad();
        let gap = look.island_gap();
        let radius = look.island_radius(&t);
        let main_style = Style::column()
            .w(Sizing::Grow(1.0))
            .h_fill()
            .min_w(0.0)
            .rounded(radius)
            .overflow_hidden()
            .bg(look.panel_bg(&t))
            .border(theme::border_width(&t, 1.0), look.glass_edge(&t));
        ui.container(Style::row().fill().p(pad).items_stretch())
            .children(|ui| {
                // The sidebar island and the gap shrink together as it closes.
                if (look.sidebar_width() * sidebar_open).round() > 0.0 {
                    self.sidebar(ui, look, true, sidebar_open);
                    ui.container(Style::default().w(gap * sidebar_open).h_fill());
                }
                ui.container(main_style)
                    .children(|ui| self.shell_main(ui, look));
            });
    }

    /// The full-window backdrop layer: theme pack wallpaper/scene, soft light or rain lanterns.
    fn backdrop(&mut self, ui: &mut Ui<'_>, look: Look, pack: Option<&ThemePack>, time: f32) {
        let dark = ui.theme().is_dark();
        let strength = look.backdrop_level();
        match look.backdrop {
            Backdrop::None => {}
            Backdrop::Theme => {
                let Some(pack) = pack else {
                    return;
                };
                if let Some(image) = pack.image.clone() {
                    let bg = pack.palette(dark).background_color();
                    ui.container(Style::stack().fill()).children(|ui| {
                        ui.image(&image).w(Sizing::FILL).h(Sizing::FILL);
                        ui.canvas(Sizing::FILL, Sizing::FILL).paint(move |p| {
                            let (w, h) = p.size();
                            let base: f32 = if dark { 0.46 } else { 0.58 };
                            let side = (base * (1.0 - 0.25 * (strength - 0.8))).clamp(0.24, 0.82);
                            p.fill_gradient(
                                Rect::new(0.0, 0.0, w, h),
                                0.0,
                                GradientShape::Linear(90.0),
                                &[
                                    ColorStop::new(bg.alpha((side + 0.10).min(0.86)), 0.0),
                                    ColorStop::new(bg.alpha(side), 0.55),
                                    ColorStop::new(bg.alpha((side - 0.06).max(0.22)), 1.0),
                                ],
                            );
                        });
                    });
                } else if pack.scene != theme_pack::Scene::None {
                    self.scene_backdrop(
                        ui,
                        pack.scene,
                        dark,
                        pack.density,
                        pack.speed,
                        time,
                        strength,
                    );
                }
            }
            Backdrop::SoftLight => {
                let palette = style::current_palette(&self.store.settings, &self.themes, dark);
                let spec = theme::palette_spec(&palette);
                ui.canvas(Sizing::FILL, Sizing::FILL).paint(move |p| {
                    wallpaper::paint_soft_light(p, &spec, dark, time, strength);
                });
                self.request_backdrop_repaint(ui);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn scene_backdrop(
        &self,
        ui: &mut Ui<'_>,
        scene: theme_pack::Scene,
        dark: bool,
        density: f32,
        speed: f32,
        time: f32,
        strength: f32,
    ) {
        let palette = style::current_palette(&self.store.settings, &self.themes, dark);
        let spec = theme::palette_spec(&palette);
        ui.canvas(Sizing::FILL, Sizing::FILL).paint(move |p| {
            wallpaper::paint_scene(p, scene, &spec, dark, density, speed, time, strength);
        });
        self.request_backdrop_repaint(ui);
    }

    fn request_backdrop_repaint(&self, ui: &mut Ui<'_>) {
        if ui.theme().motion > 0.0 {
            ui.request_repaint_after(Duration::from_millis(80));
        }
    }

    /// Opens the new-task sheet with a preset workflow stage (used by board columns).
    fn open_new_task_with_stage(&mut self, ui: &mut Ui<'_>, stage: Stage) {
        self.open_new_task(ui);
        if let Some(draft) = self.editor.as_mut() {
            draft.stage = stage;
        }
    }

    fn topbar_icons(&mut self, ui: &mut Ui<'_>) {
        let lang = self.lang();
        let mode = self.store.settings.mode;
        let icon = match mode {
            ThemeMode::System => IconName::Contrast,
            ThemeMode::Light => IconName::Sun,
            ThemeMode::Dark => IconName::Moon,
        };
        let t = ui.theme();
        let dark = t.is_dark();
        ui.container(
            Style::row()
                .items_center()
                .gap(2.0)
                .p(2.0)
                .rounded(theme::radius(&t, 10.0).min(12.0))
                .bg(t.surface.alpha(if dark { 0.72 } else { 0.9 }))
                .border(theme::border_width(&t, 1.0), t.border),
        )
        .children(|ui| {
            if ui
                .button("")
                .icon(icon)
                .icon_only()
                .ghost()
                .aria_label(i18n::appearance_tip(lang, mode))
                .tooltip(i18n::appearance_tip(lang, mode))
                .clicked()
            {
                self.cycle_appearance(ui);
            }
            if ui
                .button("")
                .icon(IconName::Gear)
                .icon_only()
                .ghost()
                .aria_label(i18n::settings_tip(lang))
                .tooltip(i18n::settings_tip(lang))
                .clicked()
            {
                self.open_settings(ui);
            }
        });
    }

    fn set_stage(&mut self, ui: &mut Ui<'_>, id: u64, stage: Stage) {
        self.store.set_stage(id, stage, self.today, unix_now());
        self.persist();
        ui.request_repaint();
    }

    /// The three-column workflow board grouped by task stage.
    /// The board's project filter: one dropdown, so the top bar keeps its width however many
    /// projects exist. The selected project shows a check; the others show their color dot.
    /// Task list / board switch, drawn in the list header and the board top bar.
    /// Picking a page is navigation, not a style tweak: it leaves the preset untouched.
    /// Sidebar show / hide toggle, styled after Winc's titlebar control. It is navigation
    /// state, not a style tweak, so it never marks the preset custom.
    fn sidebar_toggle(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let visible = self.store.settings.style.sidebar != SidebarMode::Hidden;
        let (icon, label) = if visible {
            (IconName::Sidebar, s.hide_sidebar)
        } else {
            (IconName::SidebarCollapsed, s.show_sidebar)
        };
        if ui
            .button("")
            .icon(icon)
            .icon_only()
            .ghost()
            .small()
            .aria_label(label)
            .tooltip(label)
            .clicked()
        {
            self.store.settings.style.sidebar = if visible {
                SidebarMode::Hidden
            } else {
                SidebarMode::Full
            };
            self.persist();
            ui.request_repaint();
        }
    }

    fn page_switcher(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let lang = self.lang();
        let current = self.store.settings.style.page;
        let mut page = current;
        ui.segmented(&mut page)
            .aria_label(s.page_switch)
            .children(|group| {
                for option in Page::ALL {
                    group.item(option, i18n::page_name(lang, option));
                }
            });
        if page != current {
            self.store.settings.style.page = page;
            self.persist();
            ui.request_repaint();
        }
    }

    fn board_project_filter(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        let dark = t.is_dark();
        let s = self.strings();
        let filter = self.board_project;
        let projects: Vec<(u64, String, u8)> = self
            .store
            .projects
            .iter()
            .map(|project| (project.id, project.name.clone(), project.color))
            .collect();
        let dots: Vec<Bitmap> = projects
            .iter()
            .map(|(_, _, color)| dot_bitmap(theme::list_color(*color, dark), 16))
            .collect();
        let current = projects.iter().find(|(id, _, _)| Some(*id) == filter);
        let label = current.map_or(s.board_all, |(_, name, _)| name.as_str());
        let current_dot = current.map_or_else(
            || dot_bitmap(t.muted_foreground.alpha(0.5), 16),
            |(_, _, color)| dot_bitmap(theme::list_color(*color, dark), 16),
        );
        let trigger = ui
            .button(label)
            .icon(&current_dot)
            .icon_end(IconName::ChevronDown)
            .ghost()
            .small()
            .tooltip(s.board_filter_tip)
            .response();
        let mut chosen: Option<Option<u64>> = None;
        ui.dropdown_menu(&trigger).children(|ui| {
            let item = ui.menu_item(s.board_all);
            let item = if filter.is_none() {
                item.icon(IconName::Check)
            } else {
                item
            };
            if item.clicked() {
                chosen = Some(None);
            }
            if !projects.is_empty() {
                ui.menu_separator();
            }
            for ((id, name, _), dot) in projects.iter().zip(dots.iter()) {
                let item = ui.menu_item(name);
                let item = if filter == Some(*id) {
                    item.icon(IconName::Check)
                } else {
                    item.icon(dot)
                };
                if item.clicked() {
                    chosen = Some(Some(*id));
                }
            }
        });
        if let Some(next) = chosen {
            self.board_project = next;
            ui.request_repaint();
        }
    }

    fn board_view(&mut self, ui: &mut Ui<'_>, look: Look) {
        let t = ui.theme();
        let dark = t.is_dark();
        let s = self.strings();
        let today = self.today;
        let page_bg = if look.backdrop != Backdrop::None && look.skin.translucent() {
            Color::hex(0).alpha(0.0)
        } else {
            t.background.mix(t.muted, if dark { 0.4 } else { 0.62 })
        };
        let title_bar = ui.title_bar_insets();
        let (win_w, _) = ui.window_size();
        let has_rail = look.detail_pane && win_w >= 980.0;
        let rail_w = 256.0;
        let body_w = win_w - 44.0;
        let cols_w = body_w - if has_rail { rail_w + 14.0 } else { 0.0 };
        let col_w = ((cols_w - 24.0) / 3.0).floor().max(150.0);
        // A filter whose project was deleted falls back to "all" instead of hiding every card.
        if let Some(id) = self.board_project
            && self.store.project(id).is_none()
        {
            self.board_project = None;
        }
        let filter = self.board_project;

        ui.container(Style::column().fill().bg(page_bg))
            .children(|ui| {
                if title_bar.height > 0.0 {
                    ui.container(Style::row().w_fill().h(title_bar.height))
                        .drag_window();
                }
                // Top bar.
                ui.container(
                    Style::row()
                        .w_fill()
                        .h(56.0)
                        .items_center()
                        .gap(10.0)
                        .px(22.0),
                )
                .children(|ui| {
                    // Only this page's own controls: no logo, no app name.
                    self.page_switcher(ui);
                    self.board_project_filter(ui);
                    ui.spacer();
                    ui.text_input(&mut self.query)
                        .placeholder(s.search_placeholder)
                        .aria_label(s.search_placeholder)
                        .icon(IconName::Search)
                        .w(200.0)
                        .response();
                    self.topbar_icons(ui);
                    if ui
                        .button(s.new_task)
                        .icon(IconName::Plus)
                        .primary()
                        .clicked()
                    {
                        self.open_new_task(ui);
                    }
                });

                // Columns + overview rail.
                ui.container(
                    Style::row()
                        .w_fill()
                        .h_fill()
                        .px(22.0)
                        .pb(18.0)
                        .gap(14.0)
                        .items_stretch(),
                )
                .children(|ui| {
                    let stages = [
                        (Stage::Todo, s.stage_todo, t.muted_foreground),
                        (Stage::Doing, s.stage_doing, theme::accent_ink(&t)),
                        (Stage::Done, s.stage_done, t.success),
                    ];
                    for (stage, label, tone) in stages {
                        let mut tasks: Vec<Task> = self
                            .store
                            .tasks
                            .iter()
                            .filter(|task| {
                                task.effective_stage() == stage
                                    && filter.map_or(true, |project| task.project == project)
                            })
                            .cloned()
                            .collect();
                        tasks.sort_by_key(|task| (task.scheduled_min.unwrap_or(24 * 60), task.id));
                        let tint = if dark { 0.42 } else { 0.62 };
                        let col_bg = match stage {
                            Stage::Todo => t.muted.mix(t.background, tint),
                            Stage::Doing => {
                                t.accent.mix(t.background, if dark { 0.86 } else { 0.9 })
                            }
                            Stage::Done => {
                                t.success.mix(t.background, if dark { 0.86 } else { 0.92 })
                            }
                        };
                        let col_style = Style::column()
                            .w(col_w)
                            .h_fill()
                            .p(10.0)
                            .gap(8.0)
                            .rounded(theme::radius(&t, 16.0).min(20.0))
                            .bg(col_bg.alpha(if look.skin.translucent() { 0.72 } else { 0.86 }))
                            .border(theme::border_width(&t, 1.0), t.border.mix(t.accent, 0.04));
                        ui.container(col_style).children(|ui| {
                            ui.row()
                                .w_fill()
                                .items_center()
                                .gap(7.0)
                                .px(4.0)
                                .children(|ui| {
                                    ui.container(
                                        Style::default().w(8.0).h(8.0).rounded(4.0).bg(tone),
                                    );
                                    ui.text(label).text_size(13.5).font_semibold();
                                    ui.container(
                                        Style::row()
                                            .h(19.0)
                                            .px(7.0)
                                            .items_center()
                                            .rounded(99.0)
                                            .bg(t.surface.alpha(if dark { 0.6 } else { 0.85 })),
                                    )
                                    .children(|ui| {
                                        ui.text(tasks.len().to_string())
                                            .text_size(11.0)
                                            .font_semibold()
                                            .muted()
                                            .tabular_nums(true);
                                    });
                                    ui.spacer();
                                    if stage != Stage::Done {
                                        let add = ui
                                            .button("")
                                            .icon(IconName::Plus)
                                            .icon_only()
                                            .ghost()
                                            .small()
                                            .aria_label(format!("{} {}", s.board_add, label))
                                            .tooltip(s.board_add)
                                            .response();
                                        if add.clicked() {
                                            self.open_new_task_with_stage(ui, stage);
                                        }
                                    }
                                });
                            ui.scroll().fill().children(|ui| {
                                ui.column().w_fill().gap(8.0).pb(8.0).children(|ui| {
                                    if tasks.is_empty() {
                                        ui.container(Style::default().pt(16.0)).children(|ui| {
                                            ui.text(s.board_empty).text_size(12.0).muted();
                                        });
                                    }
                                    for task in &tasks {
                                        ui.key(("board-card", task.id), |ui| {
                                            self.board_card(ui, look, task);
                                        });
                                    }
                                });
                            });
                        });
                    }
                    if has_rail {
                        self.board_rail(ui, look, today);
                    }
                });
            });
    }

    /// A task card in one board column.
    fn board_card(&mut self, ui: &mut Ui<'_>, look: Look, task: &Task) {
        let t = ui.theme();
        let dark = t.is_dark();
        let lang = self.lang();
        let s = self.strings();
        let id = task.id;
        let done = task.done;
        let stage = task.effective_stage();
        let selected = self.selected_task == Some(id);
        let card_bg = if look.skin == UiSkin::Soft {
            t.surface.mix(t.background, if dark { 0.06 } else { 0.08 })
        } else {
            look.card_bg(&t)
        };
        let style = Style::column()
            .w_fill()
            .p(11.0)
            .gap(6.0)
            .rounded(theme::radius(&t, 12.0).min(16.0))
            .bg(card_bg)
            .border(
                if selected {
                    1.5
                } else {
                    theme::border_width(&t, 1.0)
                },
                if selected {
                    t.accent.mix(t.foreground, 0.1)
                } else {
                    t.border.mix(t.foreground, 0.08).alpha(0.8)
                },
            )
            .shadow(
                if selected { 12.0 } else { 6.0 },
                if selected { 3.0 } else { 2.0 },
                if selected {
                    t.accent.alpha(if dark { 0.25 } else { 0.18 })
                } else {
                    t.shadow
                },
            );
        let title = task.title.clone();
        let notes = note_preview(&task.notes);
        let mut toggle = false;
        let mut start = false;
        let mut pause = false;
        let response = ui
            .container(style)
            .children_with_response(|ui| {
                ui.row().w_fill().items_start().gap(8.0).children(|ui| {
                    let check = art::checkbox(ui, id, done, &title);
                    if check.clicked()
                        || ui.key_pressed_on(&check, Key::Space)
                        || ui.key_pressed_on(&check, Key::Enter)
                    {
                        toggle = true;
                    }
                    ui.text(&title)
                        .w_fill()
                        .text_size(13.0)
                        .font_medium()
                        .line_clamp(2)
                        .when(done, |text| text.muted());
                });
                if !notes.is_empty() {
                    ui.text(&notes).text_size(11.5).muted().line_clamp(2);
                }
                ui.flow().w_fill().gap(5.0).children(|ui| {
                    if task.priority != Priority::None {
                        let color = if done {
                            t.muted_foreground
                        } else {
                            priority_color(task.priority, &t)
                        };
                        ui.container(
                            Style::row()
                                .h(20.0)
                                .items_center()
                                .gap(4.0)
                                .px(6.0)
                                .rounded(theme::radius(&t, 6.0).min(7.0))
                                .bg(color.alpha(if dark { 0.2 } else { 0.12 })),
                        )
                        .children(|ui| {
                            ui.icon(IconName::Flag).size(11.0).text_color(color);
                            ui.text(i18n::priority_name(lang, task.priority))
                                .text_size(10.5)
                                .font_medium()
                                .text_color(color);
                        });
                    }
                    if let Some(due) = task.due {
                        let chip = due_chip(due, self.today, done, &t, lang);
                        ui.container(
                            Style::row()
                                .h(20.0)
                                .items_center()
                                .px(6.0)
                                .rounded(theme::radius(&t, 6.0).min(7.0))
                                .bg(chip.tint),
                        )
                        .children(|ui| {
                            ui.text(chip.label)
                                .text_size(10.5)
                                .font_medium()
                                .text_color(chip.color);
                        });
                    }
                    let project_name = self.store.project_name(task.project).to_string();
                    let project_color = theme::list_color(
                        self.store.project(task.project).map_or(0, |p| p.color),
                        dark,
                    );
                    ui.container(
                        Style::row()
                            .h(20.0)
                            .items_center()
                            .gap(4.0)
                            .px(6.0)
                            .rounded(theme::radius(&t, 6.0).min(7.0))
                            .bg(t.surface.alpha(if dark { 0.7 } else { 0.9 }))
                            .border(theme::border_width(&t, 1.0), t.border),
                    )
                    .children(|ui| {
                        ui.canvas(6.0, 12.0).paint(move |p| {
                            p.rounded(Rect::new(1.0, 4.0, 4.5, 4.5), 2.25, project_color);
                        });
                        ui.text(&project_name).text_size(10.5).muted();
                    });
                });
                ui.row()
                    .w_fill()
                    .items_center()
                    .gap(6.0)
                    .pt(1.0)
                    .children(|ui| {
                        match stage {
                            Stage::Todo => {
                                if ui
                                    .button(s.board_start)
                                    .icon(IconName::Play)
                                    .outline()
                                    .small()
                                    .clicked()
                                {
                                    start = true;
                                }
                            }
                            Stage::Doing => {
                                if ui
                                    .button(s.board_pause)
                                    .icon(IconName::Pause)
                                    .ghost()
                                    .small()
                                    .clicked()
                                {
                                    pause = true;
                                }
                                ui.text(s.stage_doing)
                                    .text_size(10.5)
                                    .font_medium()
                                    .text_color(theme::accent_ink(&t));
                            }
                            Stage::Done => {
                                ui.text(s.stage_done)
                                    .text_size(10.5)
                                    .font_medium()
                                    .text_color(t.success);
                            }
                        }
                        ui.spacer();
                        if !task.follow_ups.is_empty() {
                            ui.row().items_center().gap(3.0).children(|ui| {
                                ui.icon(IconName::MessageSquare)
                                    .size(11.0)
                                    .text_color(t.muted_foreground);
                                ui.text(task.follow_ups.len().to_string())
                                    .text_size(10.5)
                                    .muted()
                                    .tabular_nums(true);
                            });
                        }
                        ui.text(format!("#{:02}", id))
                            .text_size(10.0)
                            .muted()
                            .tabular_nums(true);
                    });
            })
            .1;
        if toggle {
            self.toggle_task(id);
        } else if start {
            self.set_stage(ui, id, Stage::Doing);
        } else if pause {
            self.set_stage(ui, id, Stage::Todo);
        } else if response.clicked() {
            self.selected_task = Some(id);
            self.open_existing(ui, id);
        }
        let _ = s;
    }

    /// The optional right rail on the board: overview, week chart and project distribution.
    fn board_rail(&mut self, ui: &mut Ui<'_>, look: Look, _today: Date) {
        let t = ui.theme();
        let dark = t.is_dark();
        let s = self.strings();
        let tasks: Vec<Task> = self.store.tasks.clone();
        let total = tasks.len();
        let done = tasks.iter().filter(|task| task.done).count();
        let pct = if total == 0 { 0 } else { done * 100 / total };
        let todo_n = tasks
            .iter()
            .filter(|task| task.effective_stage() == Stage::Todo)
            .count();
        let doing_n = tasks
            .iter()
            .filter(|task| task.effective_stage() == Stage::Doing)
            .count();
        let card_bg = if look.skin == UiSkin::Soft {
            t.surface.mix(t.background, if dark { 0.08 } else { 0.12 })
        } else {
            look.card_bg(&t)
        };
        let card_style = Style::column()
            .w_fill()
            .p(13.0)
            .gap(9.0)
            .rounded(theme::radius(&t, 14.0).min(18.0))
            .bg(card_bg)
            .border(theme::border_width(&t, 1.0), t.border.mix(t.accent, 0.05))
            .shadow(if dark { 12.0 } else { 10.0 }, 2.0, t.shadow);
        ui.column().w(256.0).h_fill().gap(12.0).children(|ui| {
            ui.container(card_style.clone()).children(|ui| {
                ui.text(s.board_overview).text_size(12.5).font_semibold();
                ui.row().w_fill().items_center().gap(14.0).children(|ui| {
                    ui.canvas(68.0, 68.0).paint(move |p| {
                        let segments = 32;
                        for i in 0..segments {
                            let angle = i as f32 / segments as f32 * std::f32::consts::TAU
                                - std::f32::consts::FRAC_PI_2;
                            let (sin, cos) = angle.sin_cos();
                            let x = 34.0 + cos * 26.0;
                            let y = 34.0 + sin * 26.0;
                            let color = if i * 100 / segments < pct {
                                t.accent
                            } else {
                                t.muted
                            };
                            p.rounded(Rect::new(x - 2.2, y - 2.2, 4.4, 4.4), 2.2, color);
                        }
                        let font = Font::ui(14.0).bold();
                        let label = format!("{pct}%");
                        let w = p.measure(font, &label);
                        p.text(font, ((34.0 - w / 2.0).round(), 26.0), &label, t.foreground);
                    });
                    ui.column().gap(6.0).children(|ui| {
                        for (label, count, color) in [
                            (s.stage_todo, todo_n, t.muted_foreground),
                            (s.stage_doing, doing_n, theme::accent_ink(&t)),
                            (s.stage_done, done, t.success),
                        ] {
                            ui.row().items_center().gap(6.0).children(|ui| {
                                ui.container(Style::default().w(7.0).h(7.0).rounded(3.5).bg(color));
                                ui.text(label).text_size(12.0).muted();
                                ui.text(count.to_string())
                                    .text_size(12.0)
                                    .tabular_nums(true)
                                    .text_color(t.foreground);
                            });
                        }
                    });
                });
            });
            // Reuse the week card style with the rail's card background.
            let hold = self.store.week(self.today);
            let (days, week_total) = hold;
            let max = days.iter().copied().max().unwrap_or(0).max(1);
            let labels = i18n::week_labels(self.lang(), self.today);
            let count_label = if s.week_unit.is_empty() {
                format!("{week_total}")
            } else {
                format!("{week_total} {}", s.week_unit)
            };
            let accent = theme::accent_ink(&t);
            ui.container(card_style.clone()).children(|ui| {
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .children(|ui| {
                        ui.text(s.board_week).text_size(12.5).font_semibold();
                        ui.text(count_label).text_size(11.5).text_color(accent);
                    });
                ui.row()
                    .w_fill()
                    .items_end()
                    .gap(6.0)
                    .h(44.0)
                    .children(|ui| {
                        for (index, &count) in days.iter().enumerate() {
                            let frac = if count == 0 {
                                0.08
                            } else {
                                (count as f32 / max as f32).max(0.24)
                            };
                            let h = (frac * 36.0).max(3.0);
                            let color = if index == 6 {
                                accent
                            } else if count == 0 {
                                t.border
                            } else {
                                t.muted.mix(accent, 0.35)
                            };
                            ui.container(
                                Style::column()
                                    .w(Sizing::Grow(1.0))
                                    .h_fill()
                                    .justify_end()
                                    .items_center()
                                    .gap(4.0),
                            )
                            .children(|ui| {
                                ui.container(
                                    Style::default()
                                        .w_fill()
                                        .h(h)
                                        .rounded(theme::radius(&t, 3.0).min(4.0))
                                        .bg(color),
                                );
                                ui.text(labels[index])
                                    .text_size(10.0)
                                    .text_color(if index == 6 {
                                        accent
                                    } else {
                                        t.muted_foreground
                                    });
                            });
                        }
                    });
            });
            // Project distribution.
            let rows: Vec<(String, usize, Color)> = self
                .store
                .projects
                .iter()
                .map(|project| {
                    let n = tasks
                        .iter()
                        .filter(|task| task.project == project.id)
                        .count();
                    (
                        project.name.clone(),
                        n,
                        theme::list_color(project.color, dark),
                    )
                })
                .collect();
            ui.container(card_style).children(|ui| {
                ui.text(s.board_projects).text_size(12.5).font_semibold();
                for (name, count, color) in rows {
                    ui.row().w_fill().items_center().gap(8.0).children(|ui| {
                        ui.container(Style::default().w(7.0).h(7.0).rounded(3.5).bg(color));
                        ui.text(&name).text_size(11.5).muted().w(64.0).truncate();
                        let frac = count as f32 / total.max(1) as f32;
                        ui.container(
                            Style::row()
                                .w(Sizing::Grow(1.0))
                                .h(6.0)
                                .rounded(3.0)
                                .bg(t.muted),
                        )
                        .children(|ui| {
                            if frac > 0.0 {
                                ui.container(
                                    Style::default()
                                        .w(Sizing::Percent(frac.clamp(0.04, 1.0)))
                                        .h(6.0)
                                        .rounded(3.0)
                                        .bg(color),
                                );
                            }
                        });
                        ui.text(count.to_string())
                            .text_size(11.5)
                            .font_semibold()
                            .tabular_nums(true)
                            .text_color(t.foreground);
                    });
                }
            });
        });
    }
}

// ----- Sidebar ----------------------------------------------------------------------------

impl Tock {
    /// The sidebar panel. `open` runs 1 → 0 while it slides closed: the panel (and its
    /// island corners) narrow with it, the content keeps its full width clipped, and fades.
    fn sidebar(&mut self, ui: &mut Ui<'_>, look: Look, island: bool, open: f32) {
        let t = ui.theme();
        let dark = t.is_dark();
        let w = look.sidebar_width();
        let open = open.clamp(0.0, 1.0);
        let width = (w * open).round().max(0.0);
        let radius = look.island_radius(&t).min(width / 2.0);
        let mut style = Style::column()
            .w(width)
            .h_fill()
            .min_w(0.0)
            .overflow_hidden()
            .bg(look.side_bg(&t));
        if island {
            style = style
                .rounded(radius)
                .border(theme::border_width(&t, 1.0), look.glass_edge(&t));
        } else if look.skin != UiSkin::Classic && look.skin != UiSkin::Paper {
            style = style.border(
                theme::border_width(&t, 1.0),
                t.border.alpha(if dark { 0.7 } else { 0.55 }),
            );
        }
        ui.container(style).children(|ui| {
            ui.container(Style::column().w(w).h_fill().min_w(0.0).opacity(open))
                .children(|ui| self.sidebar_content(ui, look));
        });
    }

    fn sidebar_content(&mut self, ui: &mut Ui<'_>, look: Look) {
        let dark = ui.theme().is_dark();
        let lang = self.lang();
        let s = self.strings();
        let counts = self.store.counts(self.today);
        let view = self.view();
        let project_count = self.store.projects.len();
        let dense = look.skin == UiSkin::DenseNight;
        let title_bar = ui.title_bar_insets();
        if title_bar.height > 0.0 {
            ui.container(Style::row().w_fill().h(title_bar.height))
                .drag_window();
        }
        let island = look.islands();
        // The sidebar hugs its island border a little closer than the main panel does.
        let island_pad = look.island_inner_pad();
        let title_strip = title_bar.height > 0.0;
        ui.column()
            .w_fill()
            .h_fill()
            .px(if dense {
                10.0
            } else if island {
                (island_pad * 0.6).round().max(6.0)
            } else {
                14.0
            })
            .pt(if title_strip {
                if dense { 6.0 } else { 10.0 }
            } else if dense {
                4.0
            } else {
                8.0
            })
            .pb(if island {
                (island_pad * 0.55).round().max(6.0)
            } else {
                14.0
            })
            .children(|ui| {
                // Without an integrated title bar (full screen, tests) the toggle sits at the
                // top of the sidebar content instead of beside the window buttons.
                if !title_strip {
                    ui.row()
                        .w_fill()
                        .items_center()
                        .children(|ui| self.sidebar_toggle(ui));
                }
                // Smart views.
                ui.column()
                    .w_fill()
                    .pt(if title_strip {
                        if dense { 14.0 } else { 20.0 }
                    } else if dense {
                        2.0
                    } else {
                        4.0
                    })
                    .gap(if dense { 1.0 } else { 2.0 })
                    .children(|ui| {
                        section_label(ui, s.views);
                        let rows = [
                            (View::All, IconName::Inbox, s.view_all, counts.all),
                            (View::Today, IconName::Sun, s.view_today, counts.today),
                            (
                                View::Upcoming,
                                IconName::Calendar,
                                s.view_upcoming,
                                counts.upcoming,
                            ),
                            (
                                View::Completed,
                                IconName::Success,
                                s.view_completed,
                                counts.completed,
                            ),
                            (
                                View::Projects,
                                IconName::Folders,
                                s.view_projects,
                                project_count,
                            ),
                        ];
                        for (target, icon, label, count) in rows {
                            let selected = view == target && !self.market_open;
                            let row = nav_row(ui, look, selected, icon, label, count);
                            if row.clicked() {
                                self.select_view(ui, target);
                            }
                        }
                    });

                // Plugin marketplace.
                ui.column()
                    .w_fill()
                    .pt(if dense { 6.0 } else { 8.0 })
                    .gap(2.0)
                    .children(|ui| {
                        let row = nav_row(
                            ui,
                            look,
                            self.market_open,
                            IconName::Plug,
                            s.plugin_market,
                            0,
                        );
                        if row.clicked() {
                            self.market_open = true;
                            self.plugin_detail_open = false;
                            self.plugin_history_open = false;
                            self.query.clear();
                            self.search_focus = false;
                            ui.request_repaint();
                        }
                    });

                // Projects header.
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .pt(if dense { 10.0 } else { 16.0 })
                    .pb(4.0)
                    .pl(10.0)
                    .pr(2.0)
                    .children(|ui| {
                        ui.text(s.projects_section)
                            .text_size(11.0)
                            .font_semibold()
                            .muted()
                            .letter_spacing(0.6);
                        let add = ui
                            .button("")
                            .icon(IconName::Plus)
                            .icon_only()
                            .ghost()
                            .small()
                            .aria_label(s.project_new)
                            .tooltip(s.project_new)
                            .response();
                        if add.clicked() {
                            self.open_new_project(ui, ProjectMode::Normal);
                        }
                    });

                // Projects.
                let projects: Vec<(u64, String, u8, usize)> = self
                    .store
                    .projects
                    .iter()
                    .map(|project| {
                        (
                            project.id,
                            project.name.clone(),
                            project.color,
                            self.store.project_open(project.id),
                        )
                    })
                    .collect();
                let last_project = project_count <= 1;
                ui.scroll().fill().children(|ui| {
                    ui.column().w_fill().gap(2.0).pb(8.0).children(|ui| {
                        for (id, name, color, count) in projects {
                            ui.key(("project-row", id), |ui| {
                                let selected = view == View::Project(id) && !self.market_open;
                                let row = project_row(
                                    ui,
                                    look,
                                    selected,
                                    &name,
                                    theme::list_color(color, dark),
                                    count,
                                );
                                if row.clicked() {
                                    self.select_view(ui, View::Project(id));
                                }
                                let mut rename = false;
                                let mut remove = false;
                                ui.context_menu(&row).children(|ui| {
                                    if ui
                                        .menu_item(s.project_rename_menu)
                                        .icon(IconName::Edit)
                                        .clicked()
                                    {
                                        rename = true;
                                    }
                                    if ui
                                        .menu_item(s.project_delete_menu)
                                        .icon(IconName::Trash)
                                        .danger()
                                        .clicked()
                                    {
                                        remove = true;
                                    }
                                });
                                if rename {
                                    self.open_edit_project(ui, id);
                                }
                                if remove {
                                    if last_project {
                                        ui.toast(s.keep_one_project).warning();
                                    } else {
                                        self.deleting_project = Some(id);
                                        ui.open_dialog("delete-project");
                                    }
                                }
                            });
                        }
                    });
                });

                // This week's activity.
                self.week_card(ui);

                // Appearance and settings.
                ui.row()
                    .w_fill()
                    .items_center()
                    .gap(2.0)
                    .pt(8.0)
                    .children(|ui| {
                        let mode = self.store.settings.mode;
                        let icon = match mode {
                            ThemeMode::System => IconName::Contrast,
                            ThemeMode::Light => IconName::Sun,
                            ThemeMode::Dark => IconName::Moon,
                        };
                        if ui
                            .button("")
                            .icon(icon)
                            .icon_only()
                            .ghost()
                            .small()
                            .aria_label(i18n::appearance_tip(lang, mode))
                            .tooltip(i18n::appearance_tip(lang, mode))
                            .clicked()
                        {
                            self.cycle_appearance(ui);
                        }
                        if ui
                            .button("")
                            .icon(IconName::Gear)
                            .icon_only()
                            .ghost()
                            .small()
                            .aria_label(i18n::settings_tip(lang))
                            .tooltip(i18n::settings_tip(lang))
                            .clicked()
                        {
                            self.open_settings(ui);
                        }
                        ui.row().w_fill().justify_end().children(|ui| {
                            ui.text(format!("v{}", env!("CARGO_PKG_VERSION")))
                                .text_size(11.0)
                                .muted();
                        });
                    });
            });
    }

    /// A compact view switcher used when the sidebar is hidden and in the board bar.
    fn view_switcher(&mut self, ui: &mut Ui<'_>, label: Option<&str>) {
        let lang = self.lang();
        let s = self.strings();
        let current = label
            .map(str::to_string)
            .unwrap_or_else(|| i18n::view_title(lang, &self.store, self.view()));
        let projects: Vec<(u64, String)> = self.project_snapshot();
        let trigger = ui
            .button(&current)
            .icon_end(IconName::ChevronUpDown)
            .ghost()
            .aria_label(s.view_switcher)
            .tooltip(s.view_switcher)
            .response();
        let mut chosen: Option<View> = None;
        ui.dropdown_menu(&trigger).children(|ui| {
            let views = [
                (View::All, s.view_all),
                (View::Today, s.view_today),
                (View::Upcoming, s.view_upcoming),
                (View::Completed, s.view_completed),
                (View::Projects, s.view_projects),
            ];
            for (target, name) in views {
                let item = ui.menu_item(name);
                let item = if self.view() == target {
                    item.icon(IconName::Check)
                } else {
                    item
                };
                if item.clicked() {
                    chosen = Some(target);
                }
            }
            if !projects.is_empty() {
                ui.menu_separator();
                for (id, name) in &projects {
                    let target = View::Project(*id);
                    let item = ui.menu_item(name);
                    let item = if self.view() == target {
                        item.icon(IconName::Check)
                    } else {
                        item
                    };
                    if item.clicked() {
                        chosen = Some(target);
                    }
                }
            }
        });
        if let Some(view) = chosen {
            self.select_view(ui, view);
        }
    }

    fn week_card(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        let s = self.strings();
        let lang = self.lang();
        let today = self.today;
        let (days, total) = self.store.week(today);
        let max = days.iter().copied().max().unwrap_or(0).max(1);
        let accent = theme::accent_ink(&t);
        let soft = accent.alpha(if t.is_dark() { 0.42 } else { 0.32 });
        let track = t.border_strong.alpha(0.55);
        let hovered_day = self.week_hover.filter(|&index| index < 7);
        let count_label = if s.week_unit.is_empty() {
            format!("{total}")
        } else {
            format!("{total} {}", s.week_unit)
        };

        ui.container(
            Style::column()
                .w_fill()
                .p(12.0)
                .mb(10.0)
                .gap(8.0)
                .rounded(theme::radius(&ui.theme(), 12.0))
                .bg(t.surface)
                .border(theme::border_width(&ui.theme(), 1.0), t.border),
        )
        .children(|ui| {
            ui.row()
                .w_fill()
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.text(s.week_title).text_size(12.0).muted();
                    ui.text(count_label)
                        .text_size(12.0)
                        .font_semibold()
                        .text_color(accent);
                });
            let mut new_hover: Option<usize> = None;
            ui.row().w_fill().items_center().children(|ui| {
                for (index, &count) in days.iter().enumerate() {
                    let accessible = if s.week_unit.is_empty() {
                        format!("{count}")
                    } else {
                        format!("{count} {}", s.week_unit)
                    };
                    let response = ui
                        .canvas(Sizing::FILL, 44.0)
                        .track_pointer()
                        .aria_role(cpui::accesskit::Role::Group)
                        .aria_label(accessible)
                        .paint(move |p| {
                            let (w, h) = p.size();
                            let hovered = p.response().hovered() || p.response().focused();
                            if hovered {
                                p.rounded(
                                    Rect::new(0.0, 0.0, w, h),
                                    6.0,
                                    accent.alpha(if t.is_dark() { 0.14 } else { 0.08 }),
                                );
                            }
                            let bar_w = (w - 8.0).clamp(5.0, 12.0);
                            let x = (w - bar_w) / 2.0;
                            let top_room = 14.0;
                            let height = if count == 0 {
                                3.0
                            } else {
                                let ratio = count as f32 / max as f32;
                                ratio * (h - top_room - 4.0) + 4.0
                            };
                            if count == 0 {
                                let color = if hovered { accent.alpha(0.55) } else { track };
                                p.rounded(Rect::new(x, h - height, bar_w, height), 1.5, color);
                            } else {
                                let color = if hovered || index == 6 { accent } else { soft };
                                p.rounded(Rect::new(x, h - height, bar_w, height), 3.0, color);
                            }
                            if hovered {
                                let text = count.to_string();
                                let font = Font::ui(10.0).bold();
                                let text_w = p.measure(font, &text);
                                p.text(
                                    font,
                                    (((w - text_w) / 2.0).round(), (h - height - 12.0).max(0.0)),
                                    text,
                                    accent,
                                );
                            }
                        });
                    if response.hovered() {
                        new_hover = Some(index);
                    }
                }
            });
            if new_hover != self.week_hover {
                self.week_hover = new_hover;
                ui.request_repaint();
            }
            let labels = i18n::week_labels(lang, today);
            ui.row().w_fill().children(|ui| {
                for (index, label) in labels.iter().enumerate() {
                    let is_today = index == 6;
                    let hovered = hovered_day == Some(index);
                    ui.text(*label)
                        .text_size(10.0)
                        .text_color(if hovered || is_today {
                            accent
                        } else {
                            t.muted_foreground
                        })
                        .when(hovered || is_today, |text| text.font_semibold())
                        .w_fill()
                        .text_align(Align::Center);
                }
            });
        });
    }
}

// ----- Main area --------------------------------------------------------------------------

impl Tock {
    fn main_view(&mut self, ui: &mut Ui<'_>) {
        let searching = self.is_searching();
        let view = self.view();
        let groups = if searching {
            model::search_groups(&self.store.tasks, &self.store.projects, &self.query)
        } else {
            model::groups_for(&self.store.tasks, view, self.today)
        };

        let title_bar = ui.title_bar_insets();
        let look = self.look(ui);
        let dense = look.skin == UiSkin::DenseNight;
        let hpad: f32 = match look.skin {
            UiSkin::DenseNight => 20.0,
            UiSkin::Paper => 26.0,
            UiSkin::Soft => 28.0,
            UiSkin::Glass | UiSkin::Nocturne => 24.0,
            _ => 32.0,
        };
        // The island border already frames the content, so it sits closer to the edge (and
        // the user can tune that padding in the style settings).
        let hpad = if look.islands() {
            look.island_inner_pad()
        } else {
            hpad
        };
        ui.column().w_fill().h_fill().children(|ui| {
            // The strip above the header lets a drag on the main area move the window when the
            // system title bar is integrated (macOS); elsewhere it takes no space.
            if title_bar.height > 0.0 {
                ui.container(Style::row().w_fill().h(title_bar.height))
                    .drag_window();
            }
            ui.column()
                .w_fill()
                .h_fill()
                .px(hpad)
                .pt(if title_bar.height > 0.0 {
                    if dense { 4.0 } else { 6.0 }
                } else if dense {
                    18.0
                } else if matches!(look.skin, UiSkin::Glass | UiSkin::Nocturne) {
                    18.0
                } else {
                    26.0
                })
                .children(|ui| {
                    self.header(ui, &groups);
                    if searching {
                        if groups.is_empty() {
                            self.empty_state(ui, Empty::Search);
                        } else {
                            self.group_list(ui, &groups, true);
                        }
                    } else if view == View::Projects {
                        self.projects_overview(ui);
                    } else if view == View::Completed {
                        if groups.is_empty() {
                            self.empty_state(ui, Empty::View(view));
                        } else {
                            self.group_list(ui, &groups, false);
                        }
                    } else {
                        ui.row().w_fill().pt(20.0).children(|ui| self.quick_add(ui));
                        if groups.is_empty() {
                            self.empty_state(ui, Empty::View(view));
                        } else {
                            self.group_list(ui, &groups, false);
                        }
                    }
                });
        });
    }

    fn header(&mut self, ui: &mut Ui<'_>, groups: &[Group]) {
        let lang = self.lang();
        let s = self.strings();
        let view = self.view();
        let searching = self.is_searching();
        let title = if searching {
            s.search_title.to_string()
        } else {
            i18n::view_title(lang, &self.store, view)
        };
        let subtitle = if searching {
            let found: usize = groups.iter().map(|group| group.tasks.len()).sum();
            i18n::search_subtitle(lang, &self.query, found)
        } else {
            i18n::subtitle(lang, &self.store, view, self.today)
        };
        let completed = self.store.tasks.iter().filter(|task| task.done).count();
        let mut ask_clear = false;
        let mut ask_project = false;

        let look = self.look(ui);
        let dense = look.skin == UiSkin::DenseNight;
        let serif = look.skin.serif();
        let title_size = if look.skin == UiSkin::Paper {
            33.0
        } else if dense {
            20.0
        } else {
            28.0
        };
        let show_switcher =
            look.sidebar == SidebarMode::Hidden && self.effective_page() == Page::List;
        // With a title bar the toggle sits beside the window buttons; without one it joins the
        // header's leading row.
        let toggle_in_header = show_switcher && ui.title_bar_insets().height <= 0.0;
        ui.row().w_fill().items_center().gap(12.0).children(|ui| {
            if toggle_in_header {
                self.sidebar_toggle(ui);
            }
            // The title owns the left edge; page and view switching join the controls on the
            // right so the header reads as a title and one aligned toolbar.
            ui.column().w_fill().gap(3.0).children(|ui| {
                ui.text(title)
                    .text_size(title_size)
                    .font_semibold()
                    .when(serif, |text| text.font(style::DISPLAY_FONT))
                    .truncate();
                ui.text(subtitle)
                    .text_size(if dense { 12.0 } else { 13.0 })
                    .muted()
                    .truncate();
            });
            if show_switcher {
                self.view_switcher(ui, None);
            }
            self.page_switcher(ui);
            let search_was_focused = self.search_focused;
            let (win_w, _) = ui.window_size();
            let tight = win_w < 1000.0;
            let search = ui
                .text_input(&mut self.query)
                .placeholder(s.search_placeholder)
                .aria_label(s.search_placeholder)
                .icon(IconName::Search)
                .clearable()
                .w(if tight { 116.0 } else { 216.0 })
                .response();
            if self.search_focus {
                ui.focus(&search);
                self.search_focus = false;
            }
            // Escape in the search field clears the query and returns to the view. The field
            // drops focus on Escape, so this asks whether it had focus going into the frame.
            let escape = ui.input().keys.contains(&Key::Escape);
            if search_was_focused && escape && !self.query.is_empty() {
                self.query.clear();
                ui.request_repaint();
            }
            self.search_focused = search.focused();
            if view == View::Completed && !searching {
                if ui
                    .button(s.clear_completed)
                    .icon(IconName::Trash)
                    .outline()
                    .disabled(completed == 0)
                    .clicked()
                {
                    ask_clear = true;
                }
            } else if view == View::Projects && !searching {
                if ui
                    .button(s.project_new)
                    .icon(IconName::Plus)
                    .primary()
                    .clicked()
                {
                    ask_project = true;
                }
            } else if tight {
                if ui
                    .button("")
                    .icon(IconName::Plus)
                    .icon_only()
                    .primary()
                    .aria_label(s.new_task)
                    .tooltip(s.new_task)
                    .clicked()
                {
                    self.open_new_task(ui);
                }
            } else if ui
                .button(s.new_task)
                .icon(IconName::Plus)
                .primary()
                .clicked()
            {
                self.open_new_task(ui);
            }
        });

        if ask_clear {
            self.clearing_completed = true;
            ui.open_dialog("clear-completed");
        }
        if ask_project {
            self.open_new_project(ui, ProjectMode::Normal);
        }
    }

    fn quick_add(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        let s = self.strings();
        let focused = self.quick_focused;
        let border = if focused {
            t.accent.alpha(0.7)
        } else {
            t.border
        };
        let view = self.view();
        // In the all-tasks view the placeholder names the project the task will land in.
        let target = match view {
            View::All => View::Project(self.default_project()),
            other => other,
        };
        let placeholder = i18n::quick_placeholder(self.lang(), &self.store, target);
        let mut submit = false;
        let mut details = false;
        let empty = self.draft.is_empty();
        let pick_project = matches!(view, View::All | View::Today | View::Upcoming);

        let look = Look::new(&self.store.settings.style, t.is_dark());
        let (q_height, q_radius, q_bg) = match look.skin {
            UiSkin::Paper => (44.0, 6.0, t.background),
            UiSkin::DenseNight => (40.0, 8.0, t.surface.alpha(0.9)),
            UiSkin::Glass | UiSkin::Nocturne => (46.0, 16.0, look.card_bg(&t)),
            UiSkin::Soft => (46.0, 16.0, t.surface),
            _ => (48.0, theme::radius(&t, 12.0), t.surface),
        };
        let q_border = match look.skin {
            UiSkin::Paper => {
                if focused {
                    t.accent.mix(t.foreground, 0.15)
                } else {
                    t.border_strong.mix(t.border, 0.45)
                }
            }
            UiSkin::Glass | UiSkin::Nocturne => {
                if focused {
                    t.accent.mix(t.foreground, 0.1)
                } else {
                    look.glass_edge(&t)
                }
            }
            UiSkin::DenseNight => {
                if focused {
                    t.accent.alpha(0.7)
                } else {
                    t.border.mix(t.accent, 0.15)
                }
            }
            _ => border,
        };
        let (q_shadow, q_dy) = match look.skin {
            UiSkin::Paper | UiSkin::DenseNight => (5.0, 1.0),
            UiSkin::Glass | UiSkin::Nocturne => (14.0, 3.0),
            _ => (10.0, 2.0),
        };
        ui.container(
            Style::row()
                .w_fill()
                .h(q_height)
                .items_center()
                .gap(10.0)
                .px(14.0)
                .rounded(q_radius)
                .bg(q_bg)
                .border(theme::border_width(&t, 1.0), q_border)
                .shadow(q_shadow, q_dy, t.shadow),
        )
        .children(|ui| {
            ui.icon(IconName::Plus).size(18.0).text_color(if focused {
                theme::accent_ink(&t)
            } else {
                t.muted_foreground
            });
            let input = ui
                .text_input(&mut self.draft)
                .placeholder(placeholder)
                .aria_label(s.quick_add_label)
                .unframed()
                .w_fill()
                .response();
            if self.quick_focus {
                ui.focus(&input);
                self.quick_focus = false;
            }
            // Escape in the quick-add field clears what was typed; the field drops focus on
            // Escape, so this asks whether it had focus going into the frame.
            let escape = ui.input().keys.contains(&Key::Escape);
            if self.quick_focused && escape && !empty {
                self.draft.clear();
            }
            self.quick_focused = input.focused();
            submit = input.submitted();
            if empty {
                ui.kbd(s.quick_hint);
            }
            if pick_project {
                self.project_picker(ui);
            }
            let detail = ui
                .button("")
                .icon(IconName::Edit)
                .icon_only()
                .ghost()
                .small()
                .aria_label(s.quick_details_tip)
                .tooltip(s.quick_details_tip)
                .response();
            details = detail.clicked();
        });

        if submit {
            self.quick_submit(ui);
        }
        if details {
            self.quick_details(ui);
        }
    }

    /// The project button in the quick-add row: picks the project new tasks go to, or starts a
    /// new one.
    fn project_picker(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        let dark = t.is_dark();
        let s = self.strings();
        let current = self.default_project();
        let projects: Vec<(u64, String, u8)> = self
            .store
            .projects
            .iter()
            .map(|project| (project.id, project.name.clone(), project.color))
            .collect();
        let current_color = projects
            .iter()
            .find(|(id, _, _)| *id == current)
            .map_or(0, |(_, _, color)| *color);
        let current_name = projects
            .iter()
            .find(|(id, _, _)| *id == current)
            .map(|(_, name, _)| name.clone())
            .unwrap_or_default();
        let current_dot = dot_bitmap(theme::list_color(current_color, dark), 16);
        let dots: Vec<Bitmap> = projects
            .iter()
            .map(|(_, _, color)| dot_bitmap(theme::list_color(*color, dark), 16))
            .collect();

        let trigger = ui
            .button(&current_name)
            .icon(&current_dot)
            .icon_end(IconName::ChevronDown)
            .ghost()
            .small()
            .tooltip(s.picker_tip)
            .response();
        let mut chosen: Option<u64> = None;
        let mut create = false;
        ui.dropdown_menu(&trigger).children(|ui| {
            for ((id, name, _), dot) in projects.iter().zip(dots.iter()) {
                // The current project shows a check; the others show their color dot.
                let item = ui.menu_item(name);
                let item = if *id == current {
                    item.icon(IconName::Check)
                } else {
                    item.icon(dot)
                };
                if item.clicked() {
                    chosen = Some(*id);
                }
            }
            ui.menu_separator();
            if ui
                .menu_item(s.project_new_menu)
                .icon(IconName::Plus)
                .clicked()
            {
                create = true;
            }
        });
        if let Some(id) = chosen {
            self.last_project = id;
            ui.request_repaint();
        }
        if create {
            self.open_new_project(ui, ProjectMode::QuickTarget);
        }
    }

    fn projects_overview(&mut self, ui: &mut Ui<'_>) {
        let t = ui.theme();
        let dark = t.is_dark();
        let lang = self.lang();
        let s = self.strings();
        let projects: Vec<(u64, String, String, u8, usize, usize)> = self
            .store
            .projects
            .iter()
            .map(|project| {
                (
                    project.id,
                    project.name.clone(),
                    project.description.clone(),
                    project.color,
                    self.store.project_open(project.id),
                    self.store.project_done(project.id),
                )
            })
            .collect();
        let last_project = projects.len() <= 1;
        let mut open: Option<u64> = None;
        let mut rename: Option<u64> = None;
        let mut remove: Option<u64> = None;
        let mut create = false;

        ui.scroll().fill().children(|ui| {
            ui.column().w_fill().pt(20.0).pb(32.0).children(|ui| {
                ui.grid(300.0).w_fill().gap(14.0).children(|ui| {
                    for (id, name, description, color, open_count, done) in projects {
                        let has_description = !description.trim().is_empty();
                        let description = if has_description {
                            description.trim().to_string()
                        } else {
                            s.project_no_description.to_string()
                        };
                        let dot_color = theme::list_color(color, dark);
                        let (open_label, done_label) = i18n::project_counts(lang, open_count, done);
                        let total = open_count + done;
                        let fraction = if total == 0 {
                            0.0
                        } else {
                            done as f32 / total as f32
                        };
                        ui.key(("project-card", id), |ui| {
                            let last: Option<Rect> = ui.local("card-rect", || None);
                            let inside = last.is_some_and(|rect| {
                                ui.pointer().is_some_and(|(x, y)| {
                                    x >= rect.x
                                        && x <= rect.x + rect.w
                                        && y >= rect.y
                                        && y <= rect.y + rect.h
                                })
                            });
                            let hover = ui.animate("card-hover", if inside { 1.0 } else { 0.0 });
                            let style = Style::column()
                                .w_fill()
                                .p(16.0)
                                .gap(8.0)
                                .rounded(theme::radius(&ui.theme(), 14.0))
                                .bg(t.surface.mix(t.muted, hover * 0.45))
                                .border(
                                    theme::border_width(&ui.theme(), 1.0),
                                    t.border.mix(t.border_strong, hover),
                                );
                            let response = ui
                                .container(style)
                                .children_with_response(|ui| {
                                    ui.row().w_fill().items_center().gap(8.0).children(|ui| {
                                        ui.canvas(12.0, 22.0).paint(move |p| {
                                            p.rounded(
                                                Rect::new(0.5, 5.0, 11.0, 11.0),
                                                5.5,
                                                dot_color,
                                            );
                                        });
                                        ui.text(&name)
                                            .text_size(15.5)
                                            .font_semibold()
                                            .w_fill()
                                            .truncate();
                                        ui.icon(IconName::ChevronRight).size(15.0).text_color(
                                            t.muted_foreground.mix(t.foreground, hover),
                                        );
                                    });
                                    ui.text(&description)
                                        .text_size(12.5)
                                        .line_clamp(1)
                                        .text_color(if has_description {
                                            t.muted_foreground
                                        } else {
                                            t.muted_foreground.alpha(0.65)
                                        });
                                    ui.canvas(Sizing::FILL, 5.0).paint(move |p| {
                                        let (w, h) = p.size();
                                        p.rounded(
                                            Rect::new(0.0, 0.0, w, h),
                                            h / 2.0,
                                            p.theme().muted,
                                        );
                                        if fraction > 0.0 {
                                            p.rounded(
                                                Rect::new(0.0, 0.0, (w * fraction).max(h), h),
                                                h / 2.0,
                                                dot_color,
                                            );
                                        }
                                    });
                                    ui.row().w_fill().items_center().justify_between().children(
                                        |ui| {
                                            ui.text(open_label)
                                                .text_size(12.0)
                                                .tabular_nums(true)
                                                .text_color(t.muted_foreground);
                                            ui.text(done_label)
                                                .text_size(12.0)
                                                .tabular_nums(true)
                                                .text_color(t.muted_foreground);
                                        },
                                    );
                                })
                                .1;
                            ui.local_mut(
                                "card-rect",
                                || None,
                                |slot| {
                                    *slot = Some(response.rect());
                                },
                            );
                            if response.clicked() {
                                open = Some(id);
                            }
                            ui.context_menu(&response).children(|ui| {
                                if ui
                                    .menu_item(s.project_rename_menu)
                                    .icon(IconName::Edit)
                                    .clicked()
                                {
                                    rename = Some(id);
                                }
                                if ui
                                    .menu_item(s.project_delete_menu)
                                    .icon(IconName::Trash)
                                    .danger()
                                    .clicked()
                                {
                                    remove = Some(id);
                                }
                            });
                        });
                    }

                    // The "new project" tile closes the grid.
                    let last: Option<Rect> = ui.local("new-card-rect", || None);
                    let inside = last.is_some_and(|rect| {
                        ui.pointer().is_some_and(|(x, y)| {
                            x >= rect.x
                                && x <= rect.x + rect.w
                                && y >= rect.y
                                && y <= rect.y + rect.h
                        })
                    });
                    let hover = ui.animate("new-card-hover", if inside { 1.0 } else { 0.0 });
                    let style = Style::column()
                        .w_fill()
                        .min_h(120.0)
                        .items_center()
                        .justify_center()
                        .gap(6.0)
                        .rounded(theme::radius(&ui.theme(), 14.0))
                        .bg(t.surface.alpha(0.5 + 0.5 * hover))
                        .border(
                            theme::border_width(&ui.theme(), 1.0),
                            t.border_strong.mix(theme::accent_ink(&t), hover * 0.7),
                        )
                        .border_dashed();
                    let response = ui
                        .container(style)
                        .children_with_response(|ui| {
                            ui.icon(IconName::Plus)
                                .size(20.0)
                                .text_color(t.muted_foreground.mix(t.foreground, hover));
                            ui.text(s.project_new)
                                .text_size(13.0)
                                .text_color(t.muted_foreground.mix(t.foreground, hover));
                        })
                        .1;
                    ui.local_mut(
                        "new-card-rect",
                        || None,
                        |slot| {
                            *slot = Some(response.rect());
                        },
                    );
                    if response.clicked() {
                        create = true;
                    }
                });
            });
        });

        if let Some(id) = open {
            self.select_view(ui, View::Project(id));
        }
        if let Some(id) = rename {
            self.open_edit_project(ui, id);
        }
        if create {
            self.open_new_project(ui, ProjectMode::Normal);
        }
        if let Some(id) = remove {
            if last_project {
                ui.toast(s.keep_one_project).warning();
            } else {
                self.deleting_project = Some(id);
                ui.open_dialog("delete-project");
            }
        }
    }

    fn group_list(&mut self, ui: &mut Ui<'_>, groups: &[Group], searching: bool) {
        let view = self.view();
        let scroll_key: (u8, u64, u64) = match view {
            View::All => (0, 0, 0),
            View::Project(id) => (1, id, 0),
            View::Today => (2, 0, 0),
            View::Upcoming => (3, 0, 0),
            View::Completed => (4, 0, 0),
            View::Projects => (5, 0, 0),
        };
        ui.key(("list-scroll", scroll_key, searching), |ui| {
            ui.scroll().fill().children(|ui| {
                ui.column().w_fill().gap(2.0).pb(32.0).children(|ui| {
                    for group in groups {
                        self.group_header(ui, &group.kind, group.tasks.len());
                        for &index in &group.tasks {
                            let Some(id) = self.store.tasks.get(index).map(|task| task.id) else {
                                continue;
                            };
                            ui.key(("task", id), |ui| {
                                self.task_row(ui, index);
                            });
                        }
                    }
                });
            });
        });
    }

    fn group_header(&mut self, ui: &mut Ui<'_>, kind: &GroupKind, count: usize) {
        let t = ui.theme();
        let title = i18n::group_title(self.lang(), kind, self.today);
        let color = match kind {
            GroupKind::Overdue => t.danger,
            GroupKind::Today | GroupKind::SearchOpen => theme::accent_ink(&t),
            GroupKind::DoneToday => t.success,
            _ => t.border_strong,
        };
        let text_color = match kind {
            GroupKind::Overdue => t.danger,
            GroupKind::Today | GroupKind::SearchOpen => theme::accent_ink(&t),
            GroupKind::DoneToday => t.success,
            _ => t.muted_foreground,
        };
        ui.row()
            .w_fill()
            .items_center()
            .gap(8.0)
            .px(6.0)
            .pt(18.0)
            .pb(6.0)
            .children(|ui| {
                art::heading_dot(ui, color);
                ui.text(title)
                    .text_size(12.5)
                    .font_semibold()
                    .text_color(text_color);
                ui.container(
                    Style::row()
                        .h(18.0)
                        .px(6.0)
                        .items_center()
                        .rounded(theme::radius(&ui.theme(), 9.0))
                        .bg(t.muted),
                )
                .children(|ui| {
                    ui.text(count)
                        .text_size(11.0)
                        .tabular_nums(true)
                        .text_color(t.muted_foreground);
                });
            });
    }

    fn task_row(&mut self, ui: &mut Ui<'_>, index: usize) {
        let Some(task) = self.store.tasks.get(index) else {
            return;
        };
        let id = task.id;
        let done = task.done;
        let title = task.title.clone();
        let notes = note_preview(&task.notes);
        let follow_up_count = task.follow_ups.len();
        let project = task.project;
        let priority = task.priority;
        let due = task.due;
        let t = ui.theme();
        let dark = t.is_dark();
        let lang = self.lang();
        let s = self.strings();
        let today = self.today;
        let view = self.view();
        let searching = self.is_searching();
        let project_name = self.store.project_name(project).to_string();
        let project_color = theme::list_color(
            self.store.project(project).map_or(0, |entry| entry.color),
            dark,
        );

        // Hover is measured against the row's last rectangle, so the highlight stays while the
        // pointer is over the row's own buttons.
        let last: Option<Rect> = ui.local(("row-rect", id), || None);
        let inside = last.is_some_and(|rect| {
            ui.pointer().is_some_and(|(x, y)| {
                x >= rect.x && x <= rect.x + rect.w && y >= rect.y && y <= rect.y + rect.h
            })
        });
        let hover = ui.animate(("row-hover", id), if inside { 1.0 } else { 0.0 });
        let focus_inside: bool = ui.local(("row-focus", id), || false);
        let actions_shown = hover.max(if focus_inside { 1.0 } else { 0.0 });

        let look = Look::new(&self.store.settings.style, dark);
        // Details open in the task sheet, as in the classic list, so rows highlight on hover
        // only and never keep a selected state.
        let selected = false;
        let compact = look.skin.compact();
        let paper = look.skin == UiSkin::Paper;
        let card_rows = look.card_rows();
        let radius = look.card_radius(&t);
        let bw = theme::border_width(&t, 1.0);
        let style = if card_rows {
            let bg = if selected {
                t.accent
                    .mix(t.surface, if dark { 0.78 } else { 0.86 })
                    .alpha(if dark { 0.9 } else { 0.95 })
            } else {
                look.card_bg(&t).mix(t.surface, hover * 0.15)
            };
            let border = if selected {
                t.accent.mix(t.foreground, 0.1)
            } else if hover > 0.02 {
                t.accent.mix(t.border, 0.45).alpha(0.45 + 0.35 * hover)
            } else {
                look.glass_edge(&t)
            };
            let border_w = if selected {
                if paper { bw } else { bw.max(1.5) }
            } else {
                bw
            };
            Style::row()
                .w_fill()
                .items_start()
                .gap(11.0)
                .px(12.0)
                .py(if compact { 8.0 } else { 10.0 })
                .mb(7.0)
                .rounded(radius)
                .bg(bg)
                .border(border_w, border)
                .shadow(
                    if selected { 14.0 } else { 8.0 },
                    if selected { 3.0 } else { 2.0 },
                    if selected {
                        t.accent.alpha(if dark { 0.22 } else { 0.16 })
                    } else {
                        t.shadow
                    },
                )
        } else if paper {
            Style::row()
                .w_fill()
                .items_start()
                .gap(12.0)
                .px(10.0)
                .py(12.0)
                .rounded(10.0)
                .bg(if selected {
                    t.surface.alpha(if dark { 0.82 } else { 0.88 })
                } else {
                    t.accent.alpha(hover * if dark { 0.08 } else { 0.055 })
                })
                .border(
                    bw,
                    if selected {
                        t.accent.alpha(if dark { 0.42 } else { 0.32 })
                    } else if hover > 0.02 {
                        t.border.alpha(hover * 0.7)
                    } else {
                        Color::hex(0x000000).alpha(0.0)
                    },
                )
                .shadow(
                    if selected { 12.0 } else { 0.0 },
                    if selected { 3.0 } else { 0.0 },
                    t.shadow,
                )
        } else if compact {
            Style::row()
                .w_fill()
                .items_start()
                .gap(9.0)
                .px(8.0)
                .py(6.0)
                .rounded(radius)
                .bg(if selected {
                    t.accent.alpha(if dark { 0.16 } else { 0.09 })
                } else {
                    t.muted.alpha(hover * 0.9)
                })
                .border(
                    bw,
                    if selected {
                        t.accent.alpha(if dark { 0.36 } else { 0.26 })
                    } else {
                        t.border.alpha(hover * 0.85)
                    },
                )
        } else {
            Style::row()
                .w_fill()
                .items_start()
                .gap(12.0)
                .px(12.0)
                .py(if look.skin == UiSkin::Soft {
                    10.0
                } else {
                    11.0
                })
                .rounded(if look.skin == UiSkin::Soft {
                    14.0
                } else {
                    theme::radius(&t, 12.0)
                })
                .bg(if selected {
                    t.accent.alpha(if dark { 0.16 } else { 0.09 })
                } else {
                    t.muted.alpha(hover)
                })
                .border(
                    bw,
                    if selected {
                        t.accent.alpha(if dark { 0.34 } else { 0.24 })
                    } else {
                        t.border.alpha(hover * 0.9)
                    },
                )
        };
        let mut toggle = false;
        let mut delete = false;
        let mut focus_inside_now = false;

        let response = ui
            .container(style)
            .children_with_response(|ui| {
                let check = art::checkbox(ui, id, done, &title);
                focus_inside_now |= check.focused();
                if check.clicked()
                    || ui.key_pressed_on(&check, Key::Space)
                    || ui.key_pressed_on(&check, Key::Enter)
                {
                    toggle = true;
                }

                ui.column().w_fill().gap(3.0).children(|ui| {
                    ui.row().w_fill().items_start().gap(8.0).children(|ui| {
                        let title_size = if paper {
                            16.5
                        } else if compact {
                            13.0
                        } else {
                            15.0
                        };
                        let label = ui
                            .text(&title)
                            .w_fill()
                            .text_size(title_size)
                            .line_clamp(2)
                            .when(paper && !done, |text| text.font(style::DISPLAY_FONT));
                        if done {
                            label.muted();
                        } else {
                            label.font_medium();
                        }

                        if priority != Priority::None {
                            let flag = if done {
                                t.muted_foreground.alpha(0.6)
                            } else {
                                priority_color(priority, &t)
                            };
                            ui.row().h(22.0).items_center().children(|ui| {
                                ui.icon(IconName::Flag)
                                    .size(14.0)
                                    .text_color(flag)
                                    .tooltip(i18n::priority_tip(lang, priority));
                            });
                        }

                        if let Some(due) = due.filter(|_| view != View::Upcoming) {
                            let chip = due_chip(due, today, done, &t, lang);
                            ui.container(
                                Style::row()
                                    .h(22.0)
                                    .items_center()
                                    .gap(4.0)
                                    .px(7.0)
                                    .rounded(theme::radius(&ui.theme(), 6.0))
                                    .bg(chip.tint),
                            )
                            .children(|ui| {
                                ui.icon(IconName::Calendar)
                                    .size(12.0)
                                    .text_color(chip.color);
                                ui.text(chip.label)
                                    .text_size(12.0)
                                    .font_medium()
                                    .text_color(chip.color);
                            });
                        }
                    });

                    let show_project = searching || !matches!(view, View::Project(_));
                    if show_project || !notes.is_empty() || follow_up_count > 0 {
                        ui.row().w_fill().items_center().gap(6.0).children(|ui| {
                            if show_project {
                                ui.row().items_center().gap(4.0).children(|ui| {
                                    ui.canvas(8.0, 16.0).paint(move |p| {
                                        p.rounded(
                                            Rect::new(1.0, 5.0, 6.0, 6.0),
                                            3.0,
                                            project_color,
                                        );
                                    });
                                    ui.text(&project_name).text_size(12.5).muted();
                                });
                            }
                            if !notes.is_empty() {
                                ui.text(&notes)
                                    .text_size(12.5)
                                    .muted()
                                    .w_fill()
                                    .line_clamp(1);
                            }
                            if follow_up_count > 0 {
                                ui.row().items_center().gap(3.0).children(|ui| {
                                    ui.icon(IconName::MessageSquare)
                                        .size(12.0)
                                        .text_color(t.muted_foreground);
                                    ui.text(follow_up_count.to_string())
                                        .text_size(11.5)
                                        .muted()
                                        .tabular_nums(true);
                                });
                            }
                        });
                    }
                });

                ui.row()
                    .items_center()
                    .pt(1.0)
                    .opacity(actions_shown)
                    .children(|ui| {
                        let trash = ui
                            .button("")
                            .icon(IconName::Trash)
                            .icon_only()
                            .ghost()
                            .small()
                            .aria_label(s.delete_task)
                            .tooltip(s.delete_task)
                            .response();
                        focus_inside_now |= trash.focused();
                        if trash.clicked() {
                            delete = true;
                        }
                    });
            })
            .1;
        ui.local_mut(
            ("row-rect", id),
            || None,
            |slot| {
                *slot = Some(response.rect());
            },
        );
        ui.local_mut(
            ("row-focus", id),
            || false,
            |slot| {
                *slot = focus_inside_now;
            },
        );

        if toggle {
            self.toggle_task(id);
        }
        if delete {
            self.delete_task(ui, id);
        }
        let clicked = response.clicked();

        // Right-click menu with everything the row can do.
        let projects = self.project_snapshot();
        let mut open_menu = false;
        let mut toggle_menu = false;
        let mut delete_menu = false;
        let mut set_priority = None;
        let mut move_to = None;
        ui.context_menu(&response).children(|ui| {
            if ui.menu_item(s.open_details).icon(IconName::Edit).clicked() {
                open_menu = true;
            }
            if ui
                .menu_item(if done { s.mark_open } else { s.mark_done })
                .icon(IconName::Success)
                .clicked()
            {
                toggle_menu = true;
            }
            ui.menu_separator();
            ui.submenu(s.priority_menu)
                .icon(IconName::Flag)
                .children(|ui| {
                    for value in Priority::ALL {
                        // A check on the current choice; picking any row closes the menu.
                        let item = ui.menu_item(i18n::priority_name(lang, value));
                        let item = if value == priority {
                            item.icon(IconName::Check)
                        } else {
                            item
                        };
                        if item.clicked() {
                            set_priority = Some(value);
                        }
                    }
                });
            ui.submenu(s.move_to_project)
                .icon(IconName::Inbox)
                .children(|ui| {
                    for (project_id, name) in &projects {
                        let item = ui.menu_item(name);
                        let item = if *project_id == project {
                            item.icon(IconName::Check)
                        } else {
                            item
                        };
                        if item.clicked() {
                            move_to = Some(*project_id);
                        }
                    }
                });
            ui.menu_separator();
            if ui
                .menu_item(s.delete_task)
                .icon(IconName::Trash)
                .danger()
                .clicked()
            {
                delete_menu = true;
            }
        });

        if clicked {
            self.selected_task = Some(id);
            self.open_existing(ui, id);
        } else if open_menu {
            self.selected_task = Some(id);
            self.open_existing(ui, id);
        }
        if toggle_menu {
            self.toggle_task(id);
        }
        if delete_menu {
            self.delete_task(ui, id);
        }
        if let Some(priority) = set_priority {
            self.set_priority(id, priority);
        }
        if let Some(project) = move_to {
            self.move_task(id, project);
        }
    }

    fn empty_state(&mut self, ui: &mut Ui<'_>, kind: Empty) {
        let s = self.strings();
        let (icon, title, body, action): (IconName, String, String, Option<(&str, EmptyAction)>) =
            match kind {
                Empty::Search => (
                    IconName::Search,
                    s.empty_search_title.to_string(),
                    s.empty_search_body.replace("{}", self.query.trim()),
                    None,
                ),
                Empty::View(View::All) | Empty::View(View::Projects) => (
                    IconName::Checklist,
                    s.empty_all_title.to_string(),
                    s.empty_all_body.to_string(),
                    Some((s.empty_new_task, EmptyAction::NewTask)),
                ),
                Empty::View(View::Project(id)) => (
                    IconName::List,
                    s.empty_project_title
                        .replace("{}", self.store.project_name(id)),
                    s.empty_project_body.to_string(),
                    Some((s.empty_new_task, EmptyAction::NewTask)),
                ),
                Empty::View(View::Today) => (
                    IconName::Sun,
                    s.empty_today_title.to_string(),
                    s.empty_today_body.to_string(),
                    Some((s.empty_view_upcoming, EmptyAction::Upcoming)),
                ),
                Empty::View(View::Upcoming) => (
                    IconName::Calendar,
                    s.empty_upcoming_title.to_string(),
                    s.empty_upcoming_body.to_string(),
                    None,
                ),
                Empty::View(View::Completed) => (
                    IconName::Success,
                    s.empty_completed_title.to_string(),
                    s.empty_completed_body.to_string(),
                    None,
                ),
            };
        let mut pressed = false;
        ui.column()
            .fill()
            .items_center()
            .justify_center()
            .pb(36.0)
            .children(|ui| {
                art::empty_art(ui, icon);
                ui.column().items_center().gap(6.0).pt(8.0).children(|ui| {
                    ui.text(title).text_size(18.0).font_semibold();
                    ui.text(body)
                        .text_size(13.0)
                        .muted()
                        .w(400.0)
                        .text_align(Align::Center);
                });
                if let Some((label, _)) = action {
                    ui.row().pt(14.0).children(|ui| {
                        if ui.button(label).outline().clicked() {
                            pressed = true;
                        }
                    });
                }
            });
        if pressed {
            match action {
                Some((_, EmptyAction::NewTask)) => self.open_new_task(ui),
                Some((_, EmptyAction::Upcoming)) => self.select_view(ui, View::Upcoming),
                None => {}
            }
        }
    }
}

/// The due-date chip of a task row: its text, its ink color and its background tint.
fn due_chip(due: Date, today: Date, done: bool, t: &Theme, lang: Lang) -> Chip {
    let label = i18n::due_chip(lang, due, today);
    if done {
        return Chip {
            label,
            color: t.muted_foreground,
            tint: t.muted,
        };
    }
    if due < today {
        Chip {
            label,
            color: t.danger,
            tint: t.danger.alpha(if t.is_dark() { 0.18 } else { 0.10 }),
        }
    } else if due == today {
        Chip {
            label,
            color: theme::accent_ink(t),
            tint: t.accent.alpha(if t.is_dark() { 0.2 } else { 0.10 }),
        }
    } else {
        Chip {
            label,
            color: t.muted_foreground,
            tint: t.muted.alpha(0.7),
        }
    }
}

// ----- Task detail sheet ------------------------------------------------------------------

impl Tock {
    fn task_sheet(&mut self, ui: &mut Ui<'_>) {
        let Some(mut draft) = self.editor.take() else {
            return;
        };
        let lang = self.lang();
        let s = self.strings();
        let today = self.today;
        let is_new = draft.id.is_none();
        let projects = self.project_snapshot();
        let follow_ups: Vec<model::FollowUp> = draft
            .id
            .and_then(|id| self.store.tasks.iter().find(|task| task.id == id))
            .map(|task| task.follow_ups.clone())
            .unwrap_or_default();
        let mut action: Option<SheetAction> = None;
        let mut submit_follow_up = false;
        let mut schedule_open = self.task_schedule_open;

        ui.sheet("task")
            .title(if is_new { s.editor_new } else { s.editor_edit })
            .size(520.0)
            .children(|ui| {
                ui.scroll()
                    .fill()
                    .scrollbar(Scrollbar::Scroll)
                    .scrollbar_gutter()
                    .children(|ui| {
                        ui.column().w_fill().gap(12.0).children(|ui| {
                            let t = ui.theme();
                            let error = (draft.tried && draft.title.trim().is_empty())
                                .then_some(s.title_required);
                            let invalid = error.is_some();
                            let frame = if invalid { t.danger } else { t.border };
                            let ring_color = if invalid { t.danger } else { t.ring };

                            // The task itself: one writing surface rather than two labelled fields.
                            ui.container(
                                Style::column()
                                    .w_fill()
                                    .gap(4.0)
                                    .p(10.0)
                                    .rounded(theme::radius(&t, 12.0).min(14.0))
                                    .bg(t.background)
                                    .border(theme::border_width(&t, 1.0), frame),
                            )
                            .focus_within(|style| style.ring(3.0, ring_color))
                            .children(|ui| {
                                let title = ui
                                    .text_input(&mut draft.title)
                                    .placeholder(s.title_placeholder)
                                    .aria_label(s.field_title)
                                    .autofocus()
                                    .large()
                                    .unframed()
                                    .w_fill();
                                match error {
                                    Some(message) => title.aria_description(message).response(),
                                    None => title.response(),
                                };
                                ui.container(Style::row().w_fill().py(2.0))
                                    .children(|ui| ui.separator());
                                ui.textarea(&mut draft.notes)
                                    .placeholder(s.notes_placeholder)
                                    .aria_label(s.field_notes)
                                    .multiline(3)
                                    .max_rows(10)
                                    .unframed()
                                    .w_fill()
                                    .response();
                            });
                            if let Some(message) = error {
                                ui.text(message).text_size(12.0).text_color(t.danger);
                            }

                            // Properties sit together in one quiet card, with labels in a left
                            // column so the sheet reads as a short list instead of a form.
                            ui.container(
                                Style::column()
                                    .w_fill()
                                    .gap(2.0)
                                    .p(12.0)
                                    .rounded(theme::radius(&t, 12.0).min(14.0))
                                    .bg(t.background),
                            )
                            .children(|ui| {
                                ui.form().children(|ui| {
                                    ui.field(s.field_project).children(|ui| {
                                        let color = self
                                            .store
                                            .project(draft.project)
                                            .map_or(0, |project| project.color);
                                        let color = theme::list_color(color, t.is_dark());
                                        ui.row().w_fill().items_center().gap(8.0).children(|ui| {
                                            ui.canvas(8.0, 8.0).paint(|p| {
                                                p.rounded(
                                                    Rect::new(0.0, 0.0, 8.0, 8.0),
                                                    4.0,
                                                    color,
                                                );
                                            });
                                            ui.select(&mut draft.project, &projects)
                                                .aria_label(s.field_project)
                                                .w_fill()
                                                .response();
                                            let add = ui
                                                .button("")
                                                .icon(IconName::Plus)
                                                .ghost()
                                                .icon_only()
                                                .aria_label(s.project_new)
                                                .tooltip(s.project_new)
                                                .response();
                                            if add.clicked() {
                                                self.open_new_project(ui, ProjectMode::TaskSheet);
                                            }
                                        });
                                    });

                                    ui.field(s.field_due).children(|ui| {
                                        ui.column().w_fill().gap(6.0).children(|ui| {
                                            ui.date_picker(&mut draft.due)
                                                .placeholder(s.due_placeholder)
                                                .aria_label(s.field_due)
                                                .response();
                                            let monday = next_monday(today);
                                            let tomorrow = today.add_days(1);
                                            let mut quick = draft.due.filter(|date| {
                                                *date == today
                                                    || *date == tomorrow
                                                    || *date == monday
                                            });
                                            ui.row().w_fill().items_center().gap(2.0).children(
                                                |ui| {
                                                    if ui
                                                        .toggle_group(&mut quick)
                                                        .small()
                                                        .aria_label(s.field_due)
                                                        .children(|group| {
                                                            group.item(today, s.quick_date_today);
                                                            group.item(
                                                                tomorrow,
                                                                s.quick_date_tomorrow,
                                                            );
                                                            group.item(
                                                                monday,
                                                                s.quick_date_next_week,
                                                            );
                                                        })
                                                    {
                                                        draft.due = quick;
                                                    }
                                                    if draft.due.is_some()
                                                        && quick.is_none()
                                                        && ui
                                                            .button(s.quick_date_clear)
                                                            .small()
                                                            .ghost()
                                                            .clicked()
                                                    {
                                                        draft.due = None;
                                                    }
                                                },
                                            );
                                        });
                                    });

                                    ui.field(s.field_priority).children(|ui| {
                                        ui.radio_group(&mut draft.priority)
                                            .horizontal()
                                            .aria_label(s.field_priority)
                                            .children(|group| {
                                                for value in Priority::ALL {
                                                    group.item(
                                                        value,
                                                        i18n::priority_name(lang, value),
                                                    );
                                                }
                                            });
                                    });

                                    ui.field(s.field_status).children(|ui| {
                                        ui.segmented(&mut draft.stage).small().children(|group| {
                                            for value in Stage::ALL {
                                                let icon = match value {
                                                    Stage::Todo => IconName::Circle,
                                                    Stage::Doing => IconName::Clock,
                                                    Stage::Done => IconName::Check,
                                                };
                                                group
                                                    .item(value, i18n::stage_name(lang, value))
                                                    .icon(icon);
                                            }
                                        });
                                    });
                                });

                                ui.container(Style::row().w_fill().py(4.0))
                                    .children(|ui| ui.separator());

                                let schedule_summary = match draft.scheduled {
                                    Some(time) => format!(
                                        "{:02}:{:02} · {}",
                                        time.hour(),
                                        time.minute(),
                                        duration_text(lang, draft.duration_min)
                                    ),
                                    None => s.schedule_none.to_string(),
                                };
                                let schedule_title =
                                    format!("{} · {}", s.field_schedule, schedule_summary);
                                ui.collapsible(&schedule_title)
                                    .open(&mut schedule_open)
                                    .children(|ui| {
                                        ui.form().children(|ui| {
                                            ui.field(s.field_time).children(|ui| {
                                                ui.time_input(&mut draft.scheduled)
                                                    .step(15)
                                                    .w(116.0)
                                                    .response();
                                            });
                                            ui.field(s.field_duration).children(|ui| {
                                                ui.row().w_fill().items_center().gap(6.0).children(
                                                    |ui| {
                                                        ui.number_input(
                                                            &mut draft.duration_min,
                                                            5..=720,
                                                        )
                                                        .step(15)
                                                        .w(72.0)
                                                        .aria_label(s.field_duration)
                                                        .response();
                                                        ui.text(s.duration_unit)
                                                            .text_size(12.5)
                                                            .muted();
                                                    },
                                                );
                                            });
                                        });
                                    });
                            });

                            if !is_new {
                                ui.column().w_fill().gap(8.0).children(|ui| {
                                    ui.row().w_fill().items_center().gap(6.0).children(|ui| {
                                        ui.text(s.field_follow_ups)
                                            .text_size(12.0)
                                            .font_semibold()
                                            .muted();
                                        if !follow_ups.is_empty() {
                                            ui.text(format!("· {}", follow_ups.len()))
                                                .text_size(11.5)
                                                .muted()
                                                .tabular_nums(true);
                                        }
                                    });

                                    let composer = Style::row()
                                        .w_fill()
                                        .items_center()
                                        .gap(4.0)
                                        .p(6.0)
                                        .pl(10.0)
                                        .rounded(theme::radius(&t, 12.0).min(12.0))
                                        .bg(t.background)
                                        .border(theme::border_width(&t, 1.0), t.border);
                                    ui.container(composer)
                                        .focus_within(|style| style.ring(3.0, t.ring))
                                        .children(|ui| {
                                            let input = ui
                                                .text_input(&mut draft.follow_up_draft)
                                                .placeholder(s.follow_up_placeholder)
                                                .aria_label(s.follow_up_placeholder)
                                                .unframed()
                                                .w_fill()
                                                .response();
                                            if input.submitted() {
                                                submit_follow_up = true;
                                            }
                                            let ready = !draft.follow_up_draft.trim().is_empty();
                                            let send = ui
                                                .button("")
                                                .icon(IconName::Send)
                                                .icon_only()
                                                .small()
                                                .aria_label(s.follow_up_submit)
                                                .tooltip(s.follow_up_submit)
                                                .disabled(!ready);
                                            let send =
                                                if ready { send.primary() } else { send.ghost() };
                                            if send.clicked() {
                                                submit_follow_up = true;
                                            }
                                        });

                                    if !follow_ups.is_empty() {
                                        let mut groups: Vec<(Date, Vec<&model::FollowUp>)> =
                                            Vec::new();
                                        for follow_up in follow_ups.iter().rev() {
                                            let day = follow_up.day.unwrap_or(today);
                                            match groups.last_mut() {
                                                Some((current, items)) if *current == day => {
                                                    items.push(follow_up);
                                                }
                                                _ => groups.push((day, vec![follow_up])),
                                            }
                                        }
                                        ui.column().w_fill().gap(12.0).pt(2.0).children(|ui| {
                                            for (day, items) in groups {
                                                ui.column().w_fill().gap(6.0).children(|ui| {
                                                    ui.text(i18n::follow_up_day(lang, day, today))
                                                        .text_size(11.5)
                                                        .font_semibold()
                                                        .muted();
                                                    for follow_up in items {
                                                        let clock = format!(
                                                            "{:02}:{:02}",
                                                            follow_up.minute / 60,
                                                            follow_up.minute % 60
                                                        );
                                                        ui.row()
                                                            .w_fill()
                                                            .items_baseline()
                                                            .gap(10.0)
                                                            .children(|ui| {
                                                                ui.text(clock)
                                                                    .text_size(11.5)
                                                                    .muted()
                                                                    .tabular_nums(true)
                                                                    .w(38.0);
                                                                ui.text(&follow_up.text)
                                                                    .text_size(13.0)
                                                                    .w_fill();
                                                            });
                                                    }
                                                });
                                            }
                                        });
                                    }
                                });
                            }
                        });
                    });

                ui.row().w_fill().items_center().gap(8.0).children(|ui| {
                    if !is_new {
                        let delete = ui
                            .button(s.delete)
                            .icon(IconName::Trash)
                            .ghost()
                            .icon_only()
                            .tooltip(s.delete)
                            .response();
                        if delete.clicked() {
                            action = Some(SheetAction::Delete);
                        }
                    }
                    ui.spacer();
                    if ui.button(s.cancel).ghost().clicked() {
                        action = Some(SheetAction::Cancel);
                    }
                    let submit = if is_new { s.create_task } else { s.save };
                    if ui.button(submit).primary().clicked() {
                        action = Some(SheetAction::Save);
                    }
                });
            });

        self.task_schedule_open = schedule_open;

        if submit_follow_up && let Some(id) = draft.id {
            let text = draft.follow_up_draft.trim().to_string();
            if !text.is_empty()
                && self
                    .store
                    .add_follow_up(id, &text, today, local_minute_now(), unix_now())
            {
                draft.follow_up_draft.clear();
                self.persist();
                ui.request_repaint();
            }
        }

        match action {
            Some(SheetAction::Cancel) => {
                self.editor = None;
                ui.close_dialog("task");
            }
            Some(SheetAction::Delete) => {
                self.editor = None;
                ui.close_dialog("task");
                if let Some(id) = draft.id {
                    self.delete_task(ui, id);
                }
            }
            Some(SheetAction::Save) => {
                let title = draft.title.trim().to_string();
                if title.is_empty() {
                    draft.tried = true;
                    self.editor = Some(draft);
                    return;
                }
                self.editor = None;
                ui.close_dialog("task");
                let notes = draft.notes.trim_end().to_string();
                let scheduled_min = draft.scheduled.map(time_to_minutes);
                let duration_min = draft.duration_min.max(5);
                if let Some(id) = draft.id {
                    let now = unix_now();
                    let today = self.today;
                    if let Some(task) = self.store.tasks.iter_mut().find(|task| task.id == id) {
                        task.title = title;
                        task.notes = notes;
                        task.project = draft.project;
                        task.priority = draft.priority;
                        task.due = draft.due;
                    }
                    self.store.set_stage(id, draft.stage, today, now);
                    self.store.set_schedule(id, scheduled_min, duration_min);
                    self.last_project = draft.project;
                    self.persist();
                } else {
                    let now = unix_now();
                    let id = self.store.add_task(
                        title,
                        notes,
                        draft.project,
                        draft.priority,
                        draft.due,
                        now,
                    );
                    if draft.stage != Stage::Todo {
                        self.store.set_stage(id, draft.stage, self.today, now);
                    }
                    self.store.set_schedule(id, scheduled_min, duration_min);
                    self.last_project = draft.project;
                    if !model::view_shows(&self.store, self.view(), id, self.today) {
                        // Do not leave the new task hidden behind another view or a search.
                        self.store.settings.view = View::Project(draft.project);
                        self.query.clear();
                    } else if self.is_searching() {
                        self.query.clear();
                    }
                    self.persist();
                }
            }
            None => {
                if ui.dialog_dismissed("task") || !ui.is_dialog_open("task") {
                    self.editor = None;
                } else {
                    self.editor = Some(draft);
                }
            }
        }
    }
}

// ----- Project dialog ---------------------------------------------------------------------

impl Tock {
    fn project_dialog_ui(&mut self, ui: &mut Ui<'_>) {
        let Some(mut draft) = self.project_dialog.take() else {
            return;
        };
        let s = self.strings();
        let dark = ui.theme().is_dark();
        let is_new = draft.id.is_none();
        let mut save = false;
        let mut cancel = false;

        ui.dialog("project")
            .title(if is_new {
                s.project_new
            } else {
                s.project_rename
            })
            .children(|ui| {
                ui.column().w_fill().gap(14.0).children(|ui| {
                    let error = (draft.tried && draft.name.trim().is_empty())
                        .then_some(s.project_name_required);
                    ui.field(s.project_name)
                        .required()
                        .when_some(error, |field, message| field.error(message))
                        .children(|ui| {
                            let input = ui
                                .text_input(&mut draft.name)
                                .placeholder(s.project_name_placeholder)
                                .autofocus()
                                .w_fill()
                                .response();
                            if input.submitted() {
                                save = true;
                            }
                        });

                    ui.field(s.project_description).children(|ui| {
                        let input = ui
                            .text_input(&mut draft.description)
                            .placeholder(s.project_description_placeholder)
                            .w_fill()
                            .response();
                        if input.submitted() {
                            save = true;
                        }
                    });

                    ui.column().w_fill().gap(8.0).children(|ui| {
                        block_label(ui, s.project_color);
                        ui.row().gap(6.0).children(|ui| {
                            for color in 0..8u8 {
                                let selected = draft.color == color;
                                let label = format!("{} {}", s.project_color, color + 1);
                                let swatch = art::swatch(
                                    ui,
                                    theme::list_color(color, dark),
                                    selected,
                                    &label,
                                );
                                if swatch.clicked()
                                    || ui.key_pressed_on(&swatch, Key::Space)
                                    || ui.key_pressed_on(&swatch, Key::Enter)
                                {
                                    draft.color = color;
                                }
                            }
                        });
                    });

                    ui.row().w_fill().justify_end().gap(8.0).children(|ui| {
                        if ui.button(s.cancel).outline().clicked() {
                            cancel = true;
                        }
                        let submit = if is_new { s.project_create } else { s.save };
                        if ui.button(submit).primary().clicked() {
                            save = true;
                        }
                    });
                });
            });

        if cancel {
            self.project_dialog = None;
            ui.close_dialog("project");
        } else if save {
            let name = draft.name.trim().to_string();
            if name.is_empty() {
                draft.tried = true;
                self.project_dialog = Some(draft);
            } else {
                self.project_dialog = None;
                ui.close_dialog("project");
                let description = draft.description.trim().to_string();
                if let Some(id) = draft.id {
                    if let Some(project) = self
                        .store
                        .projects
                        .iter_mut()
                        .find(|project| project.id == id)
                    {
                        project.name = name;
                        project.description = description;
                        project.color = draft.color;
                    }
                    self.persist();
                } else {
                    let id = self
                        .store
                        .add_project(name, description, draft.color, unix_now());
                    match draft.mode {
                        ProjectMode::TaskSheet => {
                            if let Some(editor) = self.editor.as_mut() {
                                editor.project = id;
                            }
                            self.last_project = id;
                        }
                        ProjectMode::QuickTarget => {
                            self.last_project = id;
                        }
                        ProjectMode::Normal => {
                            if self.view() != View::Projects {
                                self.store.settings.view = View::Project(id);
                                self.query.clear();
                            }
                        }
                    }
                    self.persist();
                }
            }
        } else if ui.dialog_dismissed("project") || !ui.is_dialog_open("project") {
            self.project_dialog = None;
        } else {
            self.project_dialog = Some(draft);
        }
    }
}

// ----- Settings window ----------------------------------------------------------------------

/// The pages of the settings window, listed in its left rail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsPage {
    General,
    Appearance,
    Pet,
    Ai,
    Data,
    Shortcuts,
    About,
}

impl SettingsPage {
    const ALL: [SettingsPage; 7] = [
        SettingsPage::General,
        SettingsPage::Appearance,
        SettingsPage::Pet,
        SettingsPage::Ai,
        SettingsPage::Data,
        SettingsPage::Shortcuts,
        SettingsPage::About,
    ];

    fn icon(self) -> IconName {
        match self {
            SettingsPage::General => IconName::Gear,
            SettingsPage::Appearance => IconName::Palette,
            SettingsPage::Pet => IconName::Heart,
            SettingsPage::Ai => IconName::Sparkle,
            SettingsPage::Data => IconName::Database,
            SettingsPage::Shortcuts => IconName::Keyboard,
            SettingsPage::About => IconName::Info,
        }
    }

    fn label(self, s: &Strings) -> &'static str {
        match self {
            SettingsPage::General => s.settings_tab_general,
            SettingsPage::Appearance => s.settings_tab_appearance,
            SettingsPage::Pet => s.settings_tab_pet,
            SettingsPage::Ai => s.settings_tab_ai,
            SettingsPage::Data => s.settings_tab_data,
            SettingsPage::Shortcuts => s.settings_tab_shortcuts,
            SettingsPage::About => s.settings_tab_about,
        }
    }
}

/// A field of the AI page that can be edited inline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AiField {
    Url,
    Model,
    Key,
}

/// The state of the connectivity test in the AI page.
#[derive(Clone, Debug)]
enum AiTestState {
    Idle,
    Running,
    Success { status: u16, millis: u128 },
    Failed(String),
}

/// The application icon decoded once, for the About page.
fn app_icon() -> &'static Bitmap {
    static ICON: OnceLock<Bitmap> = OnceLock::new();
    ICON.get_or_init(|| {
        Bitmap::from_png(include_bytes!("../assets/icon-256.png"))
            .expect("the bundled icon is a valid PNG")
    })
}

// The geometry below follows Winc's settings card (crates/winc-app/src/layout/settings.rs):
// the card is 800 × 560, the rail 200 wide, the header row 52 high, rows 40 high (54 when
// every row of a group carries a description), the inset within a group 14 and the group
// radius 12. Keeping the numbers identical keeps the proportions and the rhythm the same.
const SETTINGS_CARD_W: f32 = 800.0;
const SETTINGS_CARD_H: f32 = 560.0;
const SETTINGS_NAV_W: f32 = 200.0;
const SETTINGS_NAV_ROW: f32 = 32.0;
const SETTINGS_NAV_GAP: f32 = 4.0;
const SETTINGS_HEADER: f32 = 52.0;
const SETTINGS_PAD: f32 = 20.0;
const SETTINGS_INSET: f32 = 14.0;
const SETTINGS_GROUP_GAP: f32 = 16.0;
const SETTINGS_BOTTOM: f32 = 24.0;
const SETTINGS_ROW: f32 = 40.0;
const SETTINGS_ROW_TALL: f32 = 54.0;
const SETTINGS_TITLE: f32 = 26.0;

const SETTINGS_CONTROL_H: f32 = 28.0;
const SETTINGS_CHOICE_W: f32 = 150.0;
const SETTINGS_BUTTON_W: f32 = 96.0;
const SETTINGS_LOGO: f32 = 64.0;
const SETTINGS_FOOTER_GAP: f32 = 24.0;
const SETTINGS_RADIUS_ROW: f32 = 6.0;
const SETTINGS_RADIUS_TAB: f32 = 8.0;
const SETTINGS_RADIUS_CARD: f32 = 12.0;

/// Ink laid over a surface for neutral tints: white on dark themes, black on light ones.
fn settings_ink(t: &Theme) -> Color {
    if t.is_dark() {
        Color::hex(0xFFFFFF)
    } else {
        Color::hex(0x000000)
    }
}

/// The page background of the settings card (Winc's `editor_bg`: the card colour).
fn settings_card_bg(t: &Theme) -> Color {
    t.background
}

/// The rail and group tint: 3.5% ink in dark, 3% in light, over the card.
fn settings_group_bg(t: &Theme) -> Color {
    settings_card_bg(t).mix(settings_ink(t), if t.is_dark() { 0.035 } else { 0.03 })
}

/// Hover tint of a row or button (5% ink in dark, 4.5% in light).
fn settings_hover(t: &Theme) -> Color {
    settings_card_bg(t).mix(settings_ink(t), if t.is_dark() { 0.05 } else { 0.045 })
}

/// Neutral selection tint (12% ink in dark, 7% in light).
fn settings_selected_inactive(t: &Theme) -> Color {
    settings_card_bg(t).mix(settings_ink(t), if t.is_dark() { 0.12 } else { 0.07 })
}

/// Hairline between rows inside a group.
fn settings_separator(t: &Theme) -> Color {
    settings_ink(t).alpha(if t.is_dark() { 0.06 } else { 0.07 })
}

/// Secondary text colour used by group headings and values.
fn settings_dim(t: &Theme) -> Color {
    t.muted_foreground
}

/// A theme card: preview of the paired palette (and animated scene) with the theme's name.
#[allow(clippy::too_many_arguments)]
fn theme_pack_tile(
    ui: &mut Ui<'_>,
    pack: Option<ThemePack>,
    dark: bool,
    default_palette: &theme::Palette,
    name: &str,
    width: f32,
    height: f32,
    selected: bool,
) -> Response {
    let default_palette = *default_palette;
    let tile_radius = theme::radius(&ui.theme(), 10.0).min(10.0);
    let inset = if selected { 2.0 } else { 1.0 };
    let preview = Rect::new(
        inset + 6.0,
        inset + 6.0,
        (width - 2.0 * inset - 12.0).max(8.0),
        (height - 2.0 * inset - 34.0).max(16.0),
    );
    let image = pack.as_ref().and_then(|pack| pack.image.clone());
    let has_image = image.is_some();
    let paint_pack = pack.clone();
    let paint_name = name.to_string();
    let mut hit = None;
    ui.container(Style::stack().w(width).h(height))
        .children(|ui| {
            ui.canvas(width, height).paint(move |p| {
                let t = *p.theme();
                let card = Rect::new(0.0, 0.0, width, height);
                let radius = theme::radius(&t, 10.0).min(10.0);
                let border = if selected {
                    theme::accent_ink(&t)
                } else {
                    t.border
                };
                p.rounded(card, radius, border);
                let inset = if selected { 2.0 } else { 1.0 };
                let inner = card.inset(inset, inset);
                let bg = if selected {
                    t.surface.mix(t.muted, 0.28)
                } else {
                    t.surface
                };
                p.rounded(inner, (radius - inset).max(2.0), bg);
                let preview = Rect::new(
                    inner.x + 6.0,
                    inner.y + 6.0,
                    (inner.w - 12.0).max(8.0),
                    (inner.h - 34.0).max(16.0),
                );
                if has_image {
                    let bg = paint_pack
                        .as_ref()
                        .map(|pack| pack.palette(dark).background_color())
                        .unwrap_or(t.muted);
                    p.rounded(preview, 6.0, bg);
                } else {
                    wallpaper::paint_preview(
                        p,
                        paint_pack.as_ref(),
                        dark,
                        &default_palette,
                        preview,
                    );
                }
                let mut outline = DrawPath::new();
                outline.rounded_rect(preview, 6.0);
                p.stroke_path(&outline, StrokeStyle::new(1.0), t.border.alpha(0.7));
                let font = Font::ui(12.0);
                let text_w = p.measure(font, &paint_name);
                let x = ((width - text_w) / 2.0).round();
                let y = preview.y + preview.h + 8.0;
                let color = if selected {
                    t.foreground
                } else {
                    t.muted_foreground
                };
                p.text(font, (x, y), &paint_name, color);
            });
            if let Some(bitmap) = &image {
                ui.container(
                    Style::default()
                        .absolute()
                        .left(preview.x)
                        .top(preview.y)
                        .w(preview.w)
                        .h(preview.h)
                        .rounded(6.0)
                        .overflow_hidden(),
                )
                .children(|ui| {
                    ui.image(bitmap).size(preview.w, preview.h);
                });
            }
            hit = Some(
                ui.canvas(width, height)
                    .focusable()
                    .keys(&[Key::Space, Key::Enter])
                    .aria_role(cpui::accesskit::Role::RadioButton)
                    .aria_label(name)
                    .rounded(tile_radius)
                    .paint(move |p| {
                        let t = *p.theme();
                        let response = p.response();
                        let preview = Rect::new(
                            inset + 6.0,
                            inset + 6.0,
                            (width - 2.0 * inset - 12.0).max(8.0),
                            (height - 2.0 * inset - 34.0).max(16.0),
                        );
                        let mut outline = DrawPath::new();
                        outline.rounded_rect(preview, 6.0);
                        p.stroke_path(&outline, StrokeStyle::new(1.0), t.border.alpha(0.7));
                        if (response.hovered() || response.focused()) && !selected {
                            let mut ring = DrawPath::new();
                            ring.rounded_rect(
                                Rect::new(0.75, 0.75, width - 1.5, height - 1.5),
                                (tile_radius - 0.75).max(2.0),
                            );
                            p.stroke_path(
                                &ring,
                                StrokeStyle::new(1.5),
                                theme::accent_ink(&t).alpha(0.75),
                            );
                        }
                    }),
            );
        });
    hit.expect("theme tile canvas")
}

/// A two-column card in the pet settings page: idle-frame preview on the left, name,
/// one-line summary and an In-use badge on the right. The whole card is a radio button.
#[allow(clippy::too_many_arguments)]
fn sprite_pet_tile(
    ui: &mut Ui<'_>,
    preview: Option<&Bitmap>,
    name: &str,
    summary: &str,
    in_use: &'static str,
    width: f32,
    height: f32,
    selected: bool,
) -> Response {
    let t = ui.theme();
    let radius = theme::radius(&t, 14.0);
    let border = if selected {
        theme::accent_ink(&t)
    } else {
        t.border
    };
    let mut hit = None;
    ui.container(Style::stack().w(width).h(height))
        .children(|ui| {
            ui.container(
                Style::row()
                    .w(width)
                    .h(height)
                    .items_center()
                    .gap(10.0)
                    .p(10.0)
                    .rounded(radius)
                    .bg(t.surface)
                    .border(if selected { 2.0 } else { 1.0 }, border),
            )
            .children(|ui| {
                ui.container(
                    Style::row()
                        .w(86.0)
                        .h(88.0)
                        .items_center()
                        .justify_center()
                        .rounded(theme::radius(&t, 12.0))
                        .bg(t.muted.mix(t.surface, 0.55)),
                )
                .children(|ui| {
                    if let Some(frame) = preview {
                        ui.image(frame).size(74.0, 80.0);
                    }
                });
                ui.column().w_fill().gap(2.0).children(|ui| {
                    ui.text(name)
                        .text_size(14.0)
                        .font_semibold()
                        .text_color(t.foreground);
                    ui.text(summary)
                        .text_size(11.5)
                        .text_color(t.muted_foreground)
                        .line_clamp(2)
                        .w_fill();
                    if selected {
                        let accent = theme::accent_ink(&t);
                        ui.row().items_center().gap(4.0).children(|ui| {
                            ui.icon(IconName::Check).size(12.0).text_color(accent);
                            ui.text(in_use).text_size(11.5).text_color(accent);
                        });
                    }
                });
            });
            hit = Some(
                ui.canvas(width, height)
                    .focusable()
                    .keys(&[Key::Space, Key::Enter])
                    .aria_role(cpui::accesskit::Role::RadioButton)
                    .aria_label(name)
                    .paint(move |p| {
                        let response = p.response();
                        if response.hovered() || response.focused() {
                            let theme = *p.theme();
                            let tint = theme::accent_ink(&theme).alpha(0.08);
                            p.rounded(Rect::new(0.0, 0.0, width, height), radius, tint);
                        }
                    }),
            );
        });
    hit.expect("pet tile canvas")
}

/// A group of settings rows: a small heading above one rounded background, as in Winc.
fn settings_group(ui: &mut Ui<'_>, title: &str, body: impl FnOnce(&mut Ui<'_>)) {
    let t = ui.theme();
    ui.column().w_fill().gap(0.0).children(|ui| {
        ui.container(Style::row().w_fill().h(SETTINGS_TITLE).items_center())
            .children(|ui| {
                ui.text(title).text_size(12.0).text_color(settings_dim(&t));
            });
        ui.container(
            Style::column()
                .w_fill()
                .rounded(SETTINGS_RADIUS_CARD)
                .bg(settings_group_bg(&t)),
        )
        .children(body);
    });
}

/// A hairline between two rows, inset like the row labels.
fn settings_divider(ui: &mut Ui<'_>) {
    let t = ui.theme();
    ui.container(Style::row().w_fill().px(SETTINGS_INSET))
        .children(|ui| {
            ui.container(Style::default().w_fill().h(1.0).bg(settings_separator(&t)));
        });
}

/// A link beside a changed setting's name: dim at rest, accent on hover.
fn settings_reset_link(ui: &mut Ui<'_>, label: &str) -> bool {
    let t = ui.theme();
    let mut local = t;
    local.accent = settings_dim(&t);
    local.accent_hover = t.accent;
    local.control_height_sm = 24.0;
    local.font_size_sm = 13.0;
    ui.with_theme(local, |ui| ui.button(label).link().small().clicked())
}

/// One row inside a group: the name on the left, the control on the right.
///
/// `described` mirrors Winc's rule: a group draws descriptions only when every row in it has
/// one, and all its rows become two-line rows of 54 pixels.
fn settings_row(
    ui: &mut Ui<'_>,
    described: bool,
    title: &str,
    description: &str,
    control: impl FnOnce(&mut Ui<'_>),
) {
    let t = ui.theme();
    let height = if described {
        SETTINGS_ROW_TALL
    } else {
        SETTINGS_ROW
    };
    ui.row()
        .w_fill()
        .h(height)
        .items_center()
        .gap(16.0)
        .px(SETTINGS_INSET)
        .children(|ui| {
            if described {
                ui.column()
                    .w_fill()
                    .gap(0.0)
                    .justify_center()
                    .children(|ui| {
                        ui.container(Style::row().w_fill().h(26.0).items_center())
                            .children(|ui| {
                                ui.text(title).text_size(13.0).text_color(t.foreground);
                            });
                        ui.container(Style::row().w_fill().h(20.0).items_center())
                            .children(|ui| {
                                ui.text(description)
                                    .text_size(12.0)
                                    .text_color(settings_dim(&t))
                                    .w_fill();
                            });
                    });
            } else {
                ui.text(title)
                    .text_size(13.0)
                    .text_color(t.foreground)
                    .w_fill();
            }
            ui.row().items_center().gap(6.0).children(control);
        });
}

/// A row that can carry Winc's dim "reset" link beside its name when the value differs
/// from the preset default. Returns whether the link was clicked.
fn settings_row_reset(
    ui: &mut Ui<'_>,
    described: bool,
    title: &str,
    description: &str,
    reset_label: &str,
    show_reset: bool,
    control: impl FnOnce(&mut Ui<'_>),
) -> bool {
    let t = ui.theme();
    let mut reset = false;
    let height = if described {
        SETTINGS_ROW_TALL
    } else {
        SETTINGS_ROW
    };
    ui.row()
        .w_fill()
        .h(height)
        .items_center()
        .gap(16.0)
        .px(SETTINGS_INSET)
        .children(|ui| {
            if described {
                ui.column()
                    .w_fill()
                    .gap(0.0)
                    .justify_center()
                    .children(|ui| {
                        ui.container(Style::row().w_fill().h(26.0).items_center().gap(8.0))
                            .children(|ui| {
                                ui.text(title).text_size(13.0).text_color(t.foreground);
                                if show_reset && settings_reset_link(ui, reset_label) {
                                    reset = true;
                                }
                            });
                        ui.container(Style::row().w_fill().h(20.0).items_center())
                            .children(|ui| {
                                ui.text(description)
                                    .text_size(12.0)
                                    .text_color(settings_dim(&t))
                                    .w_fill();
                            });
                    });
            } else {
                ui.row().w_fill().items_center().gap(8.0).children(|ui| {
                    ui.text(title).text_size(13.0).text_color(t.foreground);
                    if show_reset && settings_reset_link(ui, reset_label) {
                        reset = true;
                    }
                });
            }
            ui.row().items_center().gap(6.0).children(control);
        });
    reset
}

/// A quiet Winc-style action button: 28 high, radius 6, a faint neutral fill at rest.
fn settings_action_button(ui: &mut Ui<'_>, label: &str, loading: bool, disabled: bool) -> bool {
    let t = ui.theme();
    let mut local = t;
    local.secondary = t
        .background
        .mix(settings_ink(&t), if t.is_dark() { 0.05 } else { 0.045 });
    local.secondary_foreground = t.foreground;
    local.radius = SETTINGS_RADIUS_ROW;
    local.control_height_sm = SETTINGS_CONTROL_H;
    local.font_size_sm = 13.0;
    ui.with_theme(local, |ui| {
        ui.button(label)
            .variant(ButtonVariant::Secondary)
            .small()
            .w(SETTINGS_BUTTON_W)
            .loading(loading)
            .disabled(disabled)
            .clicked()
    })
}

/// A shortcut row: the action on the left, its key caps on the right.
fn shortcut_row(ui: &mut Ui<'_>, label: &str, keys: &[&str]) {
    let t = ui.theme();
    ui.row()
        .w_fill()
        .h(SETTINGS_ROW)
        .items_center()
        .justify_between()
        .gap(16.0)
        .px(SETTINGS_INSET)
        .children(|ui| {
            ui.text(label)
                .text_size(13.0)
                .text_color(t.foreground)
                .w_fill();
            ui.row().items_center().gap(4.0).children(|ui| {
                for key in keys {
                    ui.kbd(*key);
                }
            });
        });
}

/// A row in the settings rail: 32 high, 8px radius, neutral selection tint like Winc's.
fn settings_nav_row(ui: &mut Ui<'_>, selected: bool, icon: IconName, label: &str) -> Response {
    let t = ui.theme();
    let mut row = ui.container(
        Style::row()
            .w_fill()
            .h(SETTINGS_NAV_ROW)
            .items_center()
            .gap(8.0)
            .px(8.0)
            .rounded(SETTINGS_RADIUS_TAB),
    );
    let hover = settings_hover(&t);
    row = if selected {
        row.bg(settings_selected_inactive(&t))
    } else {
        row.hover(|style| style.bg(hover))
    };
    row.children_with_response(|ui| {
        ui.icon(icon).size(16.0).text_color(t.foreground);
        ui.text(label).text_size(13.0).text_color(t.foreground);
    })
    .1
}

/// The setting titles a page holds, for the settings search.
fn settings_titles(s: &Strings, page: SettingsPage) -> Vec<&'static str> {
    match page {
        SettingsPage::General => vec![
            s.settings_group_interface,
            s.setting_language,
            s.settings_group_window,
            s.setting_close_action,
        ],
        SettingsPage::Appearance => vec![
            s.setting_theme,
            s.settings_group_presets,
            s.settings_group_island,
            s.settings_group_panels,
            s.settings_group_backdrop,
            s.settings_group_skin,
            s.settings_group_palette,
            s.settings_group_themes,
            s.setting_accent,
        ],
        SettingsPage::Pet => vec![s.setting_pet_enabled],
        SettingsPage::Ai => vec![
            s.settings_ai_provider,
            s.settings_ai_url,
            s.settings_ai_key,
            s.settings_ai_model,
            s.settings_ai_test_button,
        ],
        SettingsPage::Data => vec![s.settings_storage, s.settings_clear_row],
        SettingsPage::Shortcuts => vec![
            s.shortcut_new,
            s.shortcut_new_details,
            s.shortcut_search,
            s.shortcut_clear_quick,
            s.shortcut_clear_search,
            s.shortcut_undo,
            s.shortcut_settings,
        ],
        SettingsPage::About => vec![s.about_built_with, s.about_rendering, s.settings_storage],
    }
}

/// How an API key is shown at rest, like Winc: eight dots and the last four characters
/// for long keys, one dot per character for short ones.
fn mask_key(key: &str, unset: &str) -> String {
    let chars: Vec<char> = key.trim().chars().collect();
    if chars.is_empty() {
        return unset.to_string();
    }
    if chars.len() > 8 {
        let tail: String = chars[chars.len() - 4..].iter().collect();
        format!("{}{}", "•".repeat(8), tail)
    } else {
        "•".repeat(chars.len())
    }
}

impl Tock {
    /// The window that shows the settings, independent of the main window.
    pub fn settings_window() -> Window {
        Window::named("settings")
    }

    /// The floating desktop pet window.
    pub fn pet_window() -> Window {
        Window::named("pet")
    }

    /// Test hook: sets the local day (`YYYY-MM-DD`) and minutes after midnight the pet's
    /// morning reminder scheduler sees.
    #[doc(hidden)]
    pub fn set_pet_clock(&mut self, today: &str, minutes: u32) {
        self.pet_clock = Some((today.to_string(), minutes));
    }

    fn pet_now(&self) -> (String, u32) {
        self.pet_clock.clone().unwrap_or_else(plugins::local_now)
    }

    /// Checks whether the pet should show its morning reminder (at most once a day from 09:00).
    fn poll_pet_reminder(&mut self, ui: &mut Ui<'_>) {
        if !self.store.settings.pet.enabled {
            return;
        }
        let (today, minutes) = self.pet_now();
        if pet::reminder_due(self.store.pet_reminded_on.as_deref(), &today, minutes) {
            self.store.pet_reminded_on = Some(today);
            self.pet_reminder_open = true;
            self.pet_input_open = false;
            self.pet_projects_open = false;
            self.pet_remind_until = Some(Instant::now() + Duration::from_secs(4));
            self.persist();
            ui.request_repaint();
        } else if self.store.pet_reminded_on.as_deref() != Some(today.as_str()) {
            ui.request_repaint_after(Duration::from_secs(20));
        }
    }

    fn pet_window_options(&self) -> Options {
        let fallback = (1100.0, 600.0);
        let anchor = self.pet_anchor.unwrap_or(fallback);
        Options::new("Tock")
            .size(pet::PET_W, pet::PET_H)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .focused(false)
            .skip_taskbar(true)
            .position(anchor.0, anchor.1)
    }

    /// Opens the pet window if the pet is enabled and not already open. Its default spot is
    /// the bottom-right corner of the monitor the calling window is on.
    fn ensure_pet_window(&mut self, ui: &mut Ui<'_>) {
        if !self.store.settings.pet.enabled || ui.is_window_open(Self::pet_window()) {
            return;
        }
        if self.pet_anchor.is_none() {
            let work = ui
                .window_monitor()
                .map(|monitor| monitor.work_area)
                .unwrap_or_else(|| Rect::new(0.0, 0.0, 1440.0, 900.0));
            // First appearance: the top-right corner of the work area. Afterwards the pet
            // returns where the user last dragged it, clamped onto the screen.
            let (x, y) = self.store.settings.pet.position.map_or(
                (work.x + work.w - pet::PET_W - 24.0, work.y + 24.0),
                |[x, y]| (x, y),
            );
            let x = x.clamp(work.x, (work.x + work.w - pet::PET_W).max(work.x));
            let y = y.clamp(work.y, (work.y + work.h - pet::PET_H).max(work.y));
            self.pet_anchor = Some((x, y));
        }
        let options = self.pet_window_options();
        ui.open_window(Self::pet_window(), options);
    }

    /// The light, warm card theme used by the pet's floating input card and reminder bubble.
    fn pet_card_theme() -> Theme {
        let mut t = Theme::light().with_font_size(13.0).with_radius(10.0);
        t.background = Color::hex(0xFFFDF7);
        t.surface = Color::hex(0xFFF6E6);
        t.foreground = Color::hex(0x3B2E28);
        t.muted_foreground = Color::hex(0x826E62);
        t.muted = Color::hex(0xF4E7D5);
        t.secondary = Color::hex(0xF7E8D3);
        t.secondary_foreground = Color::hex(0x3B2E28);
        t.border = Color::hex(0x6B5448).alpha(0.45);
        t.border_strong = Color::hex(0x5A4337);
        t.accent = Color::hex(0x6D4237);
        t.accent_hover = Color::hex(0x5A352C);
        t.accent_active = Color::hex(0x4A2B23);
        t.accent_foreground = Color::hex(0xFFFFFF);
        t.ring = Color::hex(0x6D4237);
        t.danger = Color::hex(0xB5473C);
        t.danger_foreground = Color::hex(0xFFFFFF);
        t.shadow = Color::hex(0x2B2026).alpha(0.24);
        t.tooltip = Color::hex(0x3B2E28);
        t.tooltip_foreground = Color::hex(0xFFFDF7);
        t.selection = Color::hex(0xF2D9BA);
        t
    }

    fn pet_project(&self) -> u64 {
        self.pet_project
            .filter(|id| self.store.project(*id).is_some())
            .unwrap_or_else(|| self.default_project())
    }

    fn pet_dir(&self) -> Option<PathBuf> {
        let store = self.storage.as_ref()?;
        Some(
            store
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join("pets"),
        )
    }

    fn read_pet_file(&self, file: &str) -> Option<Vec<u8>> {
        std::fs::read(self.pet_dir()?.join(file)).ok()
    }

    fn active_sprite(&self) -> Option<ActiveSprite> {
        let id = self.store.settings.pet.sprite.as_deref()?;
        if let Some(pet) = pet_sheet::bundled(id) {
            return Some(ActiveSprite::Bundled(pet));
        }
        self.store
            .installed_pets
            .iter()
            .find(|pet| pet.id == id)
            .cloned()
            .map(ActiveSprite::Installed)
    }

    fn sprite_bytes(&self, sprite: &ActiveSprite) -> Option<Vec<u8>> {
        match sprite {
            ActiveSprite::Bundled(pet) => Some(pet.bytes.to_vec()),
            ActiveSprite::Installed(pet) => self.read_pet_file(&pet.file_name()),
        }
    }

    /// The first idle frame of a bundled or installed sprite pet, cached for the settings list.
    fn sprite_preview(&mut self, id: &str) -> Option<Bitmap> {
        if let Some(frame) = self.pet_previews.get(id) {
            return Some(frame.clone());
        }
        let sprite = if let Some(pet) = pet_sheet::bundled(id) {
            ActiveSprite::Bundled(pet)
        } else {
            let pet = self
                .store
                .installed_pets
                .iter()
                .find(|pet| pet.id == id)?
                .clone();
            ActiveSprite::Installed(pet)
        };
        let bytes = self.sprite_bytes(&sprite)?;
        let (sheet, _) = pet_sheet::Sheet::decode(&bytes).ok()?;
        let frame = sheet.frame(0, 0)?;
        self.pet_previews.insert(id.to_string(), frame.clone());
        Some(frame)
    }

    /// Crops the current animation frame of a sprite pet, decoding and caching its sheet.
    fn sprite_frame(
        &mut self,
        sprite: &ActiveSprite,
        anim: SpriteAnim,
        time: f32,
    ) -> Option<Bitmap> {
        let id = sprite.id().to_string();
        let reload = self
            .pet_sheet
            .as_ref()
            .is_none_or(|(cached, _)| cached != &id);
        if reload {
            let bytes = self.sprite_bytes(sprite)?;
            let (sheet, _) = pet_sheet::Sheet::decode(&bytes).ok()?;
            self.pet_sheet = Some((id, sheet));
        }
        let (_, sheet) = self.pet_sheet.as_ref()?;
        let strip = pet_sheet::animation(sprite.version(), anim);
        let frame_ms = (pet_sheet::frame_ms(anim) as f32 / 1000.0).max(0.01);
        let frame = ((time / frame_ms).floor() as usize) % strip.frames.max(1);
        sheet.frame(strip.row, frame)
    }

    /// Reads a user-supplied pet ZIP, saves its sheet under `pets/`, selects it and returns
    /// its display name.
    fn install_zip_pet(&mut self, path: &Path) -> Result<String, String> {
        let imported = pet_sheet::import_zip(path)?;
        let dir = self
            .pet_dir()
            .ok_or_else(|| "没有数据目录，无法保存宠物".to_string())?;
        std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        let mut pet = imported.pet;
        let extension = Path::new(&pet.file)
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("webp")
            .to_string();
        // Never shadow a bundled pet's id.
        if pet_sheet::bundled(&pet.id).is_some() {
            pet.id = format!("my-{}", pet.id);
        }
        pet.file = format!("{}.{}", pet.id, extension);
        if let Some(old) = self
            .store
            .installed_pets
            .iter()
            .find(|installed| installed.id == pet.id)
            && old.file != pet.file
        {
            let _ = std::fs::remove_file(dir.join(&old.file));
        }
        std::fs::write(dir.join(&pet.file), &imported.bytes).map_err(|error| error.to_string())?;
        if let Some(existing) = self
            .store
            .installed_pets
            .iter_mut()
            .find(|installed| installed.id == pet.id)
        {
            *existing = pet.clone();
        } else {
            self.store.installed_pets.push(pet.clone());
        }
        self.pet_sheet = None;
        self.pet_previews.remove(&pet.id);
        self.store.settings.pet.sprite = Some(pet.id.clone());
        self.pet_import_error = None;
        self.pet_hovered = false;
        self.pet_pressed = false;
        self.persist();
        Ok(pet.name)
    }

    fn pet_handle_response(&mut self, ui: &mut Ui<'_>, response: &Response) {
        self.pet_hovered = response.hovered();
        self.pet_pressed = response.pressed();
        if response.pressed() {
            // Dragging the pet moves the floating window; a plain click still opens the card.
            ui.drag_window();
        }
        if response.clicked() {
            self.pet_remind_until = None;
            if self.pet_input_open {
                self.pet_input_open = false;
                self.pet_projects_open = false;
            } else {
                self.pet_input_open = true;
                self.pet_projects_open = false;
                self.pet_reminder_open = false;
                self.pet_focus_pending = true;
            }
            ui.request_repaint();
        }
    }

    fn pet_anim(&self, now: Instant) -> SpriteAnim {
        if self.pet_happy_until.is_some_and(|until| now < until) {
            SpriteAnim::Jump
        } else if self.pet_reminder_open || self.pet_remind_until.is_some_and(|until| now < until) {
            SpriteAnim::Wave
        } else if self.pet_input_open {
            SpriteAnim::Waiting
        } else if self.pet_pressed {
            if self.pet_running_left {
                SpriteAnim::RunLeft
            } else {
                SpriteAnim::RunRight
            }
        } else if self.pet_hovered {
            SpriteAnim::Wave
        } else {
            SpriteAnim::Idle
        }
    }

    /// Draws the selected spritesheet pet with the animation that matches its current mood.
    fn pet_view(&mut self, ui: &mut Ui<'_>, width: f32, height: f32, time: f32) {
        let mut sprite = self
            .active_sprite()
            .unwrap_or(ActiveSprite::Bundled(&pet_sheet::CURATED_PETS[0]));
        let anim = self.pet_anim(Instant::now());
        let mut frame = self.sprite_frame(&sprite, anim, time);
        if frame.is_none() {
            // A missing custom sheet falls back to the default bundled pet.
            sprite = ActiveSprite::Bundled(&pet_sheet::CURATED_PETS[0]);
            frame = self.sprite_frame(&sprite, anim, time);
        }
        let Some(frame) = frame else {
            return;
        };
        // Keep the 192×208 cell's aspect inside the 132×132 pet spot.
        let name = match &sprite {
            ActiveSprite::Bundled(pet) => pet.name(self.lang()).to_string(),
            ActiveSprite::Installed(pet) => pet.name.clone(),
        };
        let mut hit = None;
        ui.container(Style::stack().w(width).h(height))
            .children(|ui| {
                ui.container(
                    Style::row()
                        .w(width)
                        .h(height)
                        .justify_center()
                        .items_center(),
                )
                .children(|ui| {
                    ui.image(&frame).size(width * 0.924, height);
                });
                // The picture itself does not take clicks; a canvas over it handles
                // hovering, dragging and clicking.
                hit = Some(
                    ui.canvas(width, height)
                        .aria_role(cpui::accesskit::Role::Button)
                        .aria_label(&name)
                        .paint(|_| {}),
                );
            });
        if let Some(response) = hit {
            self.pet_handle_response(ui, &response);
        }
    }

    fn pet_today_count(&self) -> usize {
        model::groups_for(&self.store.tasks, View::Today, self.today)
            .iter()
            .map(|group| group.tasks.len())
            .sum()
    }

    /// Draws the pet window: the idle sprite alone, or the input card / reminder bubble on
    /// the left with the pet on the right. The window grows leftwards and upwards so the pet
    /// itself stays at the same spot on the desktop.
    #[doc(hidden)]
    pub fn ui_pet(&mut self, ui: &mut Ui<'_>) {
        if !self.store.settings.pet.enabled {
            ui.close_window();
            return;
        }
        self.poll_pet_reminder(ui);
        let now = Instant::now();
        let time = self.pet_born.elapsed().as_secs_f32();
        if self.pet_happy_until.is_some_and(|until| now >= until) {
            self.pet_happy_until = None;
        }
        if self.pet_remind_until.is_some_and(|until| now >= until) {
            self.pet_remind_until = None;
        }
        // Spritesheet frames step at a calm pace; idle frames are the slowest.
        let anim = self.pet_anim(now);
        ui.request_repaint_after(Duration::from_millis(pet_sheet::frame_ms(anim)));
        let expanded = self.pet_input_open || self.pet_reminder_open;
        let (win_w, win_h) = if self.pet_input_open {
            let mut card_h = 112.0;
            if self.pet_projects_open {
                let rows = self.store.projects.len().div_ceil(2).max(1) as f32;
                card_h += rows * 30.0 + (rows - 1.0) * 6.0 + 8.0;
            }
            (pet::EXPANDED_W, card_h.max(pet::PET_H))
        } else if self.pet_reminder_open {
            let count = self.pet_today_count();
            let shown = count.min(6);
            let card_h = 70.0 + shown as f32 * 28.0 + if count > shown { 22.0 } else { 0.0 };
            (pet::EXPANDED_W, card_h.clamp(pet::PET_H, pet::EXPANDED_H))
        } else {
            (pet::PET_W, pet::PET_H)
        };
        let local_pet_x: f32 = if expanded { pet::EXPANDED_PET_X } else { 0.0 };
        let local_pet_y: f32 = if expanded { win_h - pet::PET_H } else { 0.0 };
        let (cur_w, cur_h) = ui.window_size();
        let layout_changed = self.pet_layout != Some((win_w, win_h));
        if layout_changed {
            if self.pet_dragging && !self.pet_pressed {
                // A plain click toggled a panel without moving the window.
                self.pet_dragging = false;
                self.pet_drag_moved = false;
                self.pet_last_x = None;
            }
            if (cur_w - win_w).abs() > 0.5 || (cur_h - win_h).abs() > 0.5 {
                ui.set_window_size(win_w, win_h);
            }
            if let Some((anchor_x, anchor_y)) = self.pet_anchor {
                ui.set_window_position(anchor_x - local_pet_x, anchor_y - local_pet_y);
            }
            self.pet_layout = Some((win_w, win_h));
        } else if (cur_w - win_w).abs() <= 0.5 && (cur_h - win_h).abs() <= 0.5 {
            let position = ui.window_position();
            if self.pet_pressed && !self.pet_dragging {
                self.pet_dragging = true;
                self.pet_drag_moved = false;
                self.pet_last_x = None;
            }
            if self.pet_dragging {
                // A native drag runs its own event loop; after release the queued window-move
                // events arrive a frame or two later. Follow the real window position until a
                // move has actually been seen and then settles, or an early frame would
                // remember the old position and snap the pet back.
                if let Some((wx, wy)) = position {
                    let anchor = (wx + local_pet_x, wy + local_pet_y);
                    let moved = self.pet_anchor.is_none_or(|(ax, ay)| {
                        (ax - anchor.0).abs() > 0.25 || (ay - anchor.1).abs() > 0.25
                    });
                    if moved {
                        self.pet_drag_moved = true;
                        if let Some(last) = self.pet_last_x {
                            if wx < last - 0.25 {
                                self.pet_running_left = true;
                            } else if wx > last + 0.25 {
                                self.pet_running_left = false;
                            }
                        }
                        self.pet_last_x = Some(wx);
                        self.pet_anchor = Some(anchor);
                    }
                    if !self.pet_pressed && self.pet_drag_moved && !moved {
                        self.store.settings.pet.position = Some([anchor.0, anchor.1]);
                        self.persist();
                        self.pet_dragging = false;
                        self.pet_drag_moved = false;
                        self.pet_last_x = None;
                    }
                }
            } else if let (Some((anchor_x, anchor_y)), Some((wx, wy))) = (self.pet_anchor, position)
            {
                // The anchor is authoritative unless the user drags, so an initial system
                // placement can never leave the pet in the wrong corner.
                let (want_x, want_y) = (anchor_x - local_pet_x, anchor_y - local_pet_y);
                if (wx - want_x).abs() > 0.5 || (wy - want_y).abs() > 0.5 {
                    ui.set_window_position(want_x, want_y);
                }
            }
        } else {
            self.pet_last_x = None;
        }

        let card_theme = Self::pet_card_theme();
        ui.with_theme(card_theme, |ui| {
            if !expanded {
                self.pet_view(ui, pet::PET_W, pet::PET_H, time);
            } else {
                ui.row()
                    .w(win_w)
                    .h(win_h)
                    .items_end()
                    .pl(4.0)
                    .gap(4.0)
                    .children(|ui| {
                        if self.pet_input_open {
                            self.pet_input_card(ui);
                        } else {
                            self.pet_reminder_card(ui);
                        }
                        self.pet_view(ui, pet::PET_W, pet::PET_H, time);
                    });
            }
        });
    }

    fn pet_card_style() -> Style {
        Style::column()
            .w(252.0)
            .mt(14.0)
            .p(12.0)
            .gap(8.0)
            .rounded(16.0)
            .bg(Color::hex(0xFFFDF7))
            .border(2.0, Color::hex(0x5A4337))
            .shadow(12.0, 4.0, Color::hex(0x2B2026).alpha(0.2))
    }

    fn pet_input_card(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let mut submit = false;
        let mut close = false;
        let mut toggle_projects = false;
        let current = self.pet_project();
        let current_color = self
            .store
            .project(current)
            .map_or(0, |project| project.color);
        let current_name = self
            .store
            .project(current)
            .map(|project| project.name.clone())
            .unwrap_or_default();
        let current_dot = dot_bitmap(theme::list_color(current_color, false), 16);
        ui.container(Self::pet_card_style()).children(|ui| {
            ui.row().w_fill().items_center().gap(4.0).children(|ui| {
                if ui
                    .button(&current_name)
                    .icon(&current_dot)
                    .icon_end(if self.pet_projects_open {
                        IconName::ChevronUp
                    } else {
                        IconName::ChevronDown
                    })
                    .ghost()
                    .small()
                    .tooltip(s.picker_tip)
                    .clicked()
                {
                    toggle_projects = true;
                }
                ui.spacer();
                if ui
                    .button("")
                    .icon(IconName::Close)
                    .icon_only()
                    .ghost()
                    .small()
                    .aria_label(s.settings_close)
                    .tooltip(s.settings_close)
                    .clicked()
                {
                    close = true;
                }
            });
            if self.pet_projects_open && self.pet_project_list(ui) {
                self.pet_projects_open = false;
                self.pet_focus_pending = true;
                ui.request_repaint();
            }
            let mut field = None;
            ui.container(
                Style::row()
                    .w_fill()
                    .h(38.0)
                    .items_center()
                    .px(10.0)
                    .rounded(10.0)
                    .bg(Color::hex(0xFFF6E6))
                    .border(1.5, Color::hex(0x6B5448).alpha(0.45)),
            )
            .children(|ui| {
                field = Some(
                    ui.text_input(&mut self.pet_draft)
                        .placeholder(s.pet_input_placeholder)
                        .aria_label(s.pet_input_label)
                        .unframed()
                        .w_fill()
                        .response(),
                );
            });
            if let Some(field) = field {
                if self.pet_focus_pending {
                    ui.focus(&field);
                    self.pet_focus_pending = false;
                }
                submit = field.submitted();
                if field.focused() && ui.input().keys.contains(&Key::Escape) {
                    close = true;
                }
            }
        });
        if toggle_projects {
            self.pet_projects_open = !self.pet_projects_open;
            ui.request_repaint();
        }
        if submit {
            self.pet_submit(ui);
        } else if close {
            self.pet_input_open = false;
            self.pet_projects_open = false;
            self.pet_draft.clear();
            ui.request_repaint();
        }
    }

    /// The inline project chooser inside the pet's input card: a two-column grid of project
    /// chips that fits the floating window instead of a dropdown clipped by its edge.
    /// Returns whether a project was picked.
    fn pet_project_list(&mut self, ui: &mut Ui<'_>) -> bool {
        let current = self.pet_project();
        let projects: Vec<(u64, String, Bitmap)> = self
            .store
            .projects
            .iter()
            .map(|project| {
                (
                    project.id,
                    project.name.clone(),
                    dot_bitmap(theme::list_color(project.color, false), 16),
                )
            })
            .collect();
        let mut picked = None;
        ui.container(Style::grid_cols(2).w_fill().gap(6.0))
            .children(|ui| {
                for (id, name, dot) in &projects {
                    let selected = *id == current;
                    let button = ui
                        .button(name)
                        .icon(dot)
                        .small()
                        .w_fill()
                        .variant(if selected {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        });
                    if button.clicked() {
                        picked = Some(*id);
                    }
                }
            });
        if let Some(id) = picked {
            self.pet_project = Some(id);
            return true;
        }
        false
    }

    fn pet_submit(&mut self, ui: &mut Ui<'_>) {
        let content = self.pet_draft.trim().to_string();
        if content.is_empty() {
            return;
        }
        let project = self.pet_project();
        self.store.add_task(
            content,
            String::new(),
            project,
            Priority::None,
            None,
            unix_now(),
        );
        self.persist();
        self.pet_draft.clear();
        self.pet_input_open = false;
        self.pet_projects_open = false;
        self.pet_reminder_open = false;
        self.pet_remind_until = None;
        self.pet_happy_until = Some(Instant::now() + Duration::from_secs(2));
        ui.request_repaint_after(Duration::from_secs(2));
        ui.request_repaint();
    }

    fn pet_reminder_card(&mut self, ui: &mut Ui<'_>) {
        let lang = self.lang();
        let s = self.strings();
        let mut close = false;
        let entries: Vec<(String, Color, bool)> = {
            let groups = model::groups_for(&self.store.tasks, View::Today, self.today);
            let dark = ui.theme().is_dark();
            let mut rows = Vec::new();
            for group in groups {
                for index in group.tasks {
                    let task = &self.store.tasks[index];
                    let color = self
                        .store
                        .project(task.project)
                        .map_or(Color::hex(0x9A8A80), |p| theme::list_color(p.color, dark));
                    rows.push((task.title.clone(), color, group.kind == GroupKind::Overdue));
                }
            }
            rows
        };
        let count = entries.len();
        let shown = count.min(6);
        let heading = i18n::pet_reminder_heading(lang, count);
        ui.container(Self::pet_card_style()).children(|ui| {
            ui.row().w_fill().items_start().gap(6.0).children(|ui| {
                ui.text(heading).text_size(13.5).font_semibold().w_fill();
                if ui
                    .button("")
                    .icon(IconName::Close)
                    .icon_only()
                    .ghost()
                    .small()
                    .aria_label(s.settings_close)
                    .tooltip(s.settings_close)
                    .clicked()
                {
                    close = true;
                }
            });
            for (title, color, overdue) in entries.iter().take(shown) {
                ui.row().w_fill().items_center().gap(7.0).children(|ui| {
                    art::list_dot(ui, *color);
                    let text = if *overdue {
                        format!("{title} · {}", s.overdue_short)
                    } else {
                        title.clone()
                    };
                    ui.text(text)
                        .text_size(12.5)
                        .when(*overdue, |t| t.text_color(Color::hex(0xB5473C)))
                        .w_fill()
                        .truncate();
                });
            }
            if count > shown {
                ui.text(i18n::pet_reminder_more(lang, count - shown))
                    .text_size(12.0)
                    .muted();
            }
        });
        if close {
            self.pet_reminder_open = false;
            ui.request_repaint();
        }
    }

    fn settings_pet(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let lang = self.lang();
        let before = self.store.settings.pet.clone();
        let current_sprite = self.store.settings.pet.sprite.clone();
        let mut chosen_sprite: Option<String> = None;
        let mut upload_requested = false;
        let mut upload_path: Option<PathBuf> = None;
        match ui.file_dialog_outcome("pet-zip") {
            Some(FileDialogOutcome::Chosen(paths)) => upload_path = paths.first().cloned(),
            Some(FileDialogOutcome::Unavailable) => {
                self.pet_import_error = Some("无法打开文件选择器".into());
            }
            _ => {}
        }

        settings_group(ui, s.settings_group_pet, |ui| {
            settings_row(ui, false, s.setting_pet_enabled, "", |ui| {
                ui.switch(&mut self.store.settings.pet.enabled, "")
                    .aria_label(s.setting_pet_enabled)
                    .response();
            });
        });

        let (win_w, _) = ui.window_size();
        let body_w = (win_w - SETTINGS_NAV_W - 1.0 - SETTINGS_PAD * 2.0).max(0.0);
        let inner_w = (body_w - SETTINGS_INSET * 2.0).max(0.0);
        let tile_w = ((inner_w - 14.0) / 2.0).floor().max(180.0);
        let tile_h = 112.0;

        // Bundled curated pets.
        let curated: Vec<(
            &'static BundledPet,
            Option<Bitmap>,
            &'static str,
            &'static str,
            bool,
        )> = pet_sheet::CURATED_PETS
            .iter()
            .map(|pet| {
                let preview = self.sprite_preview(pet.id);
                (
                    pet,
                    preview,
                    pet.name(lang),
                    pet.summary(lang),
                    current_sprite.as_deref() == Some(pet.id),
                )
            })
            .collect();
        settings_group(ui, s.settings_group_curated_pets, |ui| {
            ui.container(
                Style::column()
                    .w_fill()
                    .px(SETTINGS_INSET)
                    .py(14.0)
                    .gap(14.0),
            )
            .children(|ui| {
                for row in curated.chunks(2) {
                    ui.row().w_fill().gap(14.0).children(|ui| {
                        for (pet, preview, name, summary, selected) in row {
                            let tile = sprite_pet_tile(
                                ui,
                                preview.as_ref(),
                                name,
                                summary,
                                s.pet_in_use,
                                tile_w,
                                tile_h,
                                *selected,
                            );
                            if (tile.clicked()
                                || ui.key_pressed_on(&tile, Key::Space)
                                || ui.key_pressed_on(&tile, Key::Enter))
                                && !*selected
                            {
                                chosen_sprite = Some(pet.id.to_string());
                            }
                        }
                    });
                }
            });
        });

        // User-installed ZIP pets and the upload button.
        let installed: Vec<(InstalledPet, Option<Bitmap>, bool)> = self
            .store
            .installed_pets
            .clone()
            .into_iter()
            .map(|pet| {
                let preview = self.sprite_preview(&pet.id);
                let selected = current_sprite.as_deref() == Some(pet.id.as_str());
                (pet, preview, selected)
            })
            .collect();
        let import_error = self.pet_import_error.clone();
        settings_group(ui, s.settings_group_custom_pets, |ui| {
            ui.row()
                .w_fill()
                .min_h(SETTINGS_ROW)
                .items_center()
                .gap(10.0)
                .px(SETTINGS_INSET)
                .children(|ui| {
                    if ui
                        .button(s.pet_upload_zip)
                        .small()
                        .variant(ButtonVariant::Secondary)
                        .clicked()
                    {
                        upload_requested = true;
                    }
                    ui.spacer();
                    let dim = settings_dim(&ui.theme());
                    ui.text(s.pet_upload_hint).text_size(11.5).text_color(dim);
                });
            if let Some(error) = &import_error {
                settings_divider(ui);
                let danger = ui.theme().danger;
                ui.container(
                    Style::row()
                        .w_fill()
                        .min_h(40.0)
                        .items_center()
                        .px(SETTINGS_INSET),
                )
                .children(|ui| {
                    ui.text(format!("{}: {error}", s.pet_import_failed))
                        .text_size(12.0)
                        .text_color(danger)
                        .w_fill()
                        .line_clamp(2);
                });
            }
            if !installed.is_empty() {
                settings_divider(ui);
                ui.container(
                    Style::column()
                        .w_fill()
                        .px(SETTINGS_INSET)
                        .py(14.0)
                        .gap(14.0),
                )
                .children(|ui| {
                    for row in installed.chunks(2) {
                        ui.row().w_fill().gap(14.0).children(|ui| {
                            for (pet, preview, selected) in row {
                                let tile = sprite_pet_tile(
                                    ui,
                                    preview.as_ref(),
                                    &pet.name,
                                    &pet.summary,
                                    s.pet_in_use,
                                    tile_w,
                                    tile_h,
                                    *selected,
                                );
                                if (tile.clicked()
                                    || ui.key_pressed_on(&tile, Key::Space)
                                    || ui.key_pressed_on(&tile, Key::Enter))
                                    && !*selected
                                {
                                    chosen_sprite = Some(pet.id.clone());
                                }
                            }
                        });
                    }
                });
            }
        });

        if upload_requested {
            self.pet_import_error = None;
            ui.show_file_dialog(
                "pet-zip",
                FileDialog::open_file()
                    .filter("Pet ZIP", &["zip"])
                    .title(s.pet_upload_zip),
            );
        }
        if let Some(path) = upload_path {
            if let Err(error) = self.install_zip_pet(&path) {
                self.pet_import_error = Some(error);
            }
            ui.request_repaint();
        }
        if let Some(sprite) = chosen_sprite {
            self.store.settings.pet.sprite = Some(sprite);
            self.pet_hovered = false;
            self.pet_pressed = false;
        }
        let changed = self.store.settings.pet != before;
        if changed {
            self.persist();
            ui.request_repaint();
            if let Some(waker) = &self.waker {
                waker.wake();
            }
            if self.store.settings.pet.enabled {
                self.ensure_pet_window(ui);
            }
        }
    }

    /// Renders the settings window. Exposed for tests that drive its pages directly.
    #[doc(hidden)]
    pub fn ui_settings(&mut self, ui: &mut Ui<'_>) {
        if self.settings_style_pending {
            self.settings_style_pending = false;
            self.apply_window_style(ui);
        }
        self.poll_ai_test();
        self.poll_plugin_run(ui);
        self.poll_plugin_schedule(ui);
        self.settings_window_ui(ui);
        self.poll_pet_reminder(ui);
        if ui.window() == Self::settings_window() {
            self.ensure_pet_window(ui);
        }
    }

    /// Opens the settings window, or raises it when it is already open. A window of its own,
    /// centred over the main window, with native macOS rounded corners, shadow and traffic
    /// lights; there is no title text, the content starts under the transparent title bar.
    pub fn open_settings(&mut self, ui: &mut Ui<'_>) {
        let mut options = Options::new(self.strings().settings_title)
            .size(SETTINGS_CARD_W, SETTINGS_CARD_H)
            .min_size(SETTINGS_CARD_W, SETTINGS_CARD_H)
            .integrated_title_bar(true)
            .fonts(style::font_set());
        // Centre over the main window (the window asking), as Winc does for its settings.
        let (main_w, main_h) = ui.window_size();
        if let Some((main_x, main_y)) = ui.window_position() {
            options = options.position(
                (main_x + (main_w - SETTINGS_CARD_W) / 2.0).round(),
                (main_y + (main_h - SETTINGS_CARD_H) / 2.0).round(),
            );
        } else {
            options = options.centered();
        }
        self.settings_style_pending = true;
        ui.open_window(Self::settings_window(), options);
    }

    fn poll_ai_test(&mut self) {
        let Some(receiver) = &self.ai_rx else {
            return;
        };
        match receiver.try_recv() {
            Ok(outcome) => {
                self.ai_rx = None;
                self.ai_test = match outcome {
                    ai::Outcome::Success { status, millis } => {
                        AiTestState::Success { status, millis }
                    }
                    ai::Outcome::Failure(message) => AiTestState::Failed(message),
                };
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.ai_rx = None;
                self.ai_test = AiTestState::Failed(String::new());
            }
        }
    }

    fn start_ai_test(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let config = self.store.settings.ai.clone();
        let url = config.api_url.trim().to_string();
        let key = config.api_key.trim().to_string();
        let model = config.model.trim().to_string();
        if url.is_empty() {
            self.ai_test = AiTestState::Failed(s.settings_ai_missing_url.to_string());
            return;
        }
        if model.is_empty() {
            self.ai_test = AiTestState::Failed(s.settings_ai_missing_model.to_string());
            return;
        }
        let (sender, receiver) = channel();
        let waker = ui.waker();
        std::thread::spawn(move || {
            let outcome = ai::test_connection(&url, &key, &model);
            let _ = sender.send(outcome);
            waker.wake();
        });
        self.ai_rx = Some(receiver);
        self.ai_test = AiTestState::Running;
    }

    /// Puts one AI field back to its preset default (clearing the key).
    fn restore_ai_default(&mut self, field: AiField) {
        let provider = self.store.settings.ai.provider;
        match field {
            AiField::Url => self.store.settings.ai.api_url = provider.default_url().to_string(),
            AiField::Model => self.store.settings.ai.model = provider.default_model().to_string(),
            AiField::Key => self.store.settings.ai.api_key.clear(),
        }
        self.settings_edit = None;
        self.ai_test = AiTestState::Idle;
        self.persist();
    }

    /// The preset default of one AI field.
    fn ai_field_default(&self, field: AiField) -> &'static str {
        let provider = self.store.settings.ai.provider;
        match field {
            AiField::Url => provider.default_url(),
            AiField::Model => provider.default_model(),
            AiField::Key => "",
        }
    }

    /// Whether an AI field differs from its preset default (shows Winc's reset link).
    fn ai_field_changed(&self, field: AiField) -> bool {
        let value = match field {
            AiField::Url => &self.store.settings.ai.api_url,
            AiField::Model => &self.store.settings.ai.model,
            AiField::Key => &self.store.settings.ai.api_key,
        };
        value.trim() != self.ai_field_default(field)
    }

    /// Switches the AI provider. A preset fills in its address and usual model unless the
    /// fields still hold the previous preset's values; Custom keeps what is there to edit.
    fn choose_ai_provider(&mut self, now: AiProvider) {
        let before = self.store.settings.ai.provider;
        if before == now {
            return;
        }
        let old_url = self.store.settings.ai.api_url.clone();
        let old_model = self.store.settings.ai.model.clone();
        self.store.settings.ai.provider = now;
        if now != AiProvider::Custom {
            if old_url.trim().is_empty() || old_url == before.default_url() {
                self.store.settings.ai.api_url = now.default_url().to_string();
            }
            if old_model.trim().is_empty() || old_model == before.default_model() {
                self.store.settings.ai.model = now.default_model().to_string();
            }
        }
        self.settings_edit = None;
        self.ai_test = AiTestState::Idle;
        self.persist();
    }

    /// The right side of an editable AI row: a right-aligned mute value that opens an inline
    /// field, like Winc's text setting. Enter or leaving the field saves; Escape restores.
    fn ai_field_control(&mut self, ui: &mut Ui<'_>, field: AiField) {
        let s = self.strings();
        let t = ui.theme();
        let editing = matches!(self.settings_edit, Some((active, _)) if active == field);
        if editing {
            if ui.input().keys.contains(&Key::Escape) {
                if let Some((_, original)) = self.settings_edit.take() {
                    match field {
                        AiField::Url => self.store.settings.ai.api_url = original,
                        AiField::Model => self.store.settings.ai.model = original,
                        AiField::Key => self.store.settings.ai.api_key = original,
                    }
                }
                self.ai_test = AiTestState::Idle;
                return;
            }
            let ring = if matches!(self.settings_edit, Some((active, _)) if active == field) {
                t.accent
            } else {
                t.border
            };
            let response = ui
                .container(
                    Style::row()
                        .w(SETTINGS_CHOICE_W)
                        .h(SETTINGS_CONTROL_H)
                        .items_center()
                        .px(8.0)
                        .rounded(SETTINGS_RADIUS_ROW)
                        .bg(settings_card_bg(&t))
                        .border(theme::border_width(&ui.theme(), 1.5), ring),
                )
                .children(|ui| match field {
                    AiField::Url => ui
                        .text_input(&mut self.store.settings.ai.api_url)
                        .aria_label(s.settings_ai_url)
                        .autofocus()
                        .unframed()
                        .w_fill()
                        .response(),
                    AiField::Model => ui
                        .text_input(&mut self.store.settings.ai.model)
                        .aria_label(s.settings_ai_model)
                        .autofocus()
                        .unframed()
                        .w_fill()
                        .response(),
                    AiField::Key => ui
                        .text_input(&mut self.store.settings.ai.api_key)
                        .aria_label(s.settings_ai_key)
                        .password()
                        .autofocus()
                        .unframed()
                        .w_fill()
                        .response(),
                });
            if response.submitted() || response.lost_focus() {
                self.settings_edit = None;
                self.ai_test = AiTestState::Idle;
                self.persist();
            }
            return;
        }
        let (value, shown) = match field {
            AiField::Url => {
                let value = self.store.settings.ai.api_url.clone();
                let shown = if value.trim().is_empty() {
                    s.ai_not_set.to_string()
                } else {
                    value.clone()
                };
                (value, shown)
            }
            AiField::Model => {
                let value = self.store.settings.ai.model.clone();
                let shown = if value.trim().is_empty() {
                    s.ai_not_set.to_string()
                } else {
                    value.clone()
                };
                (value, shown)
            }
            AiField::Key => {
                let value = self.store.settings.ai.api_key.clone();
                let shown = mask_key(&value, s.ai_not_set);
                (value, shown)
            }
        };
        let mut local = t;
        local.foreground = t.muted_foreground;
        local.control_height_sm = SETTINGS_CONTROL_H;
        local.radius = SETTINGS_RADIUS_ROW;
        local.muted = settings_hover(&t);
        let clicked = ui.with_theme(local, |ui| ui.button(&shown).ghost().small().clicked());
        if clicked {
            self.settings_edit = Some((field, value));
            ui.request_repaint();
        }
    }

    fn settings_window_ui(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let page = self.settings_page;
        let t = ui.theme();
        let bar = ui.title_bar_insets();
        let searching = !self.settings_search.trim().is_empty();

        // Escape closes the window unless a field, the search, or a confirmation is using it.
        let escape = ui.input().keys.contains(&Key::Escape);
        if escape
            && self.settings_edit.is_none()
            && !searching
            && !self.clearing_completed
            && self.deleting_project.is_none()
        {
            ui.close_window();
            return;
        }
        // A toast shown over this window (after clearing completed tasks) can be undone here.
        if ui.action(Command::Undo) {
            self.undo(ui);
        }

        let rail_bg = settings_group_bg(&t);
        let card_bg = settings_card_bg(&t);
        let dim = settings_dim(&t);
        let title = if searching {
            s.search_title
        } else {
            page.label(s)
        };

        ui.container(Style::row().fill().bg(card_bg))
            .children(|ui| {
                // Left rail, as in Winc: 200 wide, the transparent title bar's traffic lights
                // float over its top, then the search box and the pages 32 high with a 4px gap.
                ui.column()
                    .w(SETTINGS_NAV_W)
                    .h_fill()
                    .bg(rail_bg)
                    .drag_window()
                    .children(|ui| {
                        if bar.height > 0.0 {
                            ui.container(Style::row().w_fill().h(bar.height))
                                .drag_window();
                        }
                        ui.column().w_fill().pt(8.0).px(8.0).children(|ui| {
                            self.settings_search_box(ui);
                        });
                        ui.column()
                            .w_fill()
                            .pt(8.0)
                            .px(8.0)
                            .gap(SETTINGS_NAV_GAP)
                            .children(|ui| {
                                for candidate in SettingsPage::ALL {
                                    let selected = candidate == page && !searching;
                                    let row = settings_nav_row(
                                        ui,
                                        selected,
                                        candidate.icon(),
                                        candidate.label(s),
                                    );
                                    if row.clicked() {
                                        self.settings_page = candidate;
                                        self.settings_search.clear();
                                        ui.request_repaint();
                                    }
                                }
                            });
                    });

                // The 1px shade between the rail and the page, as in Winc's settings card.
                ui.container(Style::default().w(1.0).h_fill().bg(t.border));

                // Right page: 52px header with the breadcrumb, then the scrolling body. The close
                // button is the native red traffic light over the rail; Escape closes as well.
                ui.column().w_fill().h_fill().bg(card_bg).children(|ui| {
                    ui.container(
                        Style::row()
                            .w_fill()
                            .h(SETTINGS_HEADER)
                            .items_center()
                            .pl(SETTINGS_PAD),
                    )
                    .drag_window()
                    .children(|ui| {
                        ui.row().items_center().gap(4.0).children(|ui| {
                            ui.text(s.settings_title).text_size(13.0).text_color(dim);
                            ui.icon(IconName::ChevronRight).size(12.0).text_color(dim);
                            ui.text(title).text_size(13.0).text_color(t.foreground);
                        });
                    });
                    // Stack so the thin Winc-style scrollbar can sit over the scrolling body.
                    ui.container(Style::stack().w_fill().h_fill())
                        .children(|ui| {
                            let (_, scroll) = ui
                                .scroll()
                                .scrollbar(Scrollbar::Never)
                                .fill()
                                .children_with_response(|ui| {
                                    ui.column()
                                        .w_fill()
                                        .px(SETTINGS_PAD)
                                        .pt(0.0)
                                        .pb(SETTINGS_BOTTOM)
                                        .gap(SETTINGS_GROUP_GAP)
                                        .children(|ui| {
                                            if searching {
                                                self.settings_search_results(ui);
                                            } else {
                                                match page {
                                                    SettingsPage::General => {
                                                        self.settings_general(ui)
                                                    }
                                                    SettingsPage::Appearance => {
                                                        self.settings_appearance(ui)
                                                    }
                                                    SettingsPage::Pet => self.settings_pet(ui),
                                                    SettingsPage::Ai => self.settings_ai(ui),
                                                    SettingsPage::Data => self.settings_data(ui),
                                                    SettingsPage::Shortcuts => {
                                                        self.settings_shortcuts(ui)
                                                    }
                                                    SettingsPage::About => self.settings_about(ui),
                                                }
                                            }
                                        });
                                });
                            self.settings_scrollbar(ui, &scroll);
                        });
                });
            });

        // The confirmation for clearing completed tasks appears over this window.
        self.confirm_dialogs(ui);
        self.show_plugin_notices(ui);
    }

    /// Winc's settings scrollbar: 4px wide, radius 2, right inset 3 and 4px top/bottom room,
    /// ink at 18% (36% while at the right edge or dragging), shown while scrolling or when
    /// the pointer is at the body's right edge. Dragging moves the scroll offset.
    fn settings_scrollbar(&mut self, ui: &mut Ui<'_>, scroll: &Response) {
        let Some(metrics) = ui.scroll_metrics(scroll) else {
            return;
        };
        let max = metrics.max_offset();
        if max <= 0.0 {
            self.settings_scroll_grab = None;
            return;
        }
        let now = Instant::now();
        if (metrics.offset - self.settings_scroll_seen).abs() > 0.5 {
            self.settings_scroll_seen = metrics.offset;
            self.settings_scroll_until = Some(now + Duration::from_millis(700));
            ui.request_repaint_after(Duration::from_millis(750));
        }
        let (win_w, win_h) = ui.window_size();
        let near_edge = ui
            .pointer()
            .is_some_and(|(x, y)| x >= win_w - 14.0 && y >= SETTINGS_HEADER && y <= win_h);
        let show = near_edge
            || self.settings_scroll_grab.is_some()
            || self.settings_scroll_until.is_some_and(|until| now < until);
        if !show {
            return;
        }
        let track_h = (metrics.viewport - 8.0).max(1.0);
        let len = (track_h * metrics.viewport / metrics.extent)
            .max(24.0)
            .min(track_h);
        let start = (track_h - len) * (metrics.offset / max).clamp(0.0, 1.0);
        let t = ui.theme();
        let ink = settings_ink(&t);
        let active = near_edge || self.settings_scroll_grab.is_some();
        let alpha = if t.is_dark() {
            if active { 0.32 } else { 0.16 }
        } else if active {
            0.36
        } else {
            0.18
        };
        let thumb = ui
            .container(
                Style::default()
                    .absolute()
                    .right(3.0)
                    .top(4.0 + start)
                    .w(4.0)
                    .h(len)
                    .rounded(theme::radius(&ui.theme(), 2.0))
                    .bg(ink.alpha(alpha)),
            )
            .children_with_response(|_| {})
            .1;
        if thumb.pressed() {
            if let Some((_, py)) = ui.pointer() {
                match self.settings_scroll_grab {
                    Some((start_y, start_offset)) => {
                        let room = (track_h - len).max(1.0);
                        let offset = (start_offset + (py - start_y) * (max / room)).clamp(0.0, max);
                        ui.set_scroll_offset(scroll, offset);
                        self.settings_scroll_until = Some(now + Duration::from_millis(700));
                    }
                    None => self.settings_scroll_grab = Some((py, metrics.offset)),
                }
            }
        } else if self.settings_scroll_grab.is_some() {
            self.settings_scroll_grab = None;
        }
    }

    fn settings_search_box(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let t = ui.theme();
        let focused = self.settings_search_focused;
        let fill = settings_selected_inactive(&t);
        let border = if focused { t.accent } else { fill };
        ui.container(
            Style::row()
                .w_fill()
                .h(SETTINGS_CONTROL_H)
                .items_center()
                .gap(5.0)
                .px(7.0)
                .rounded(SETTINGS_RADIUS_ROW)
                .bg(fill)
                .border(if focused { 1.5 } else { 1.0 }, border),
        )
        .children(|ui| {
            ui.icon(IconName::Search)
                .size(14.0)
                .text_color(settings_dim(&t));
            let input = ui
                .text_input(&mut self.settings_search)
                .placeholder(s.settings_search_placeholder)
                .aria_label(s.settings_search_placeholder)
                .unframed()
                .w_fill()
                .response();
            if focused && ui.input().keys.contains(&Key::Escape) && !self.settings_search.is_empty()
            {
                self.settings_search.clear();
                ui.request_repaint();
            }
            self.settings_search_focused = input.focused();
        });
    }

    fn settings_search_results(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let needle = self.settings_search.trim().to_lowercase();
        let groups: Vec<(SettingsPage, Vec<&'static str>)> = SettingsPage::ALL
            .iter()
            .filter_map(|&page| {
                let hits: Vec<&'static str> = settings_titles(s, page)
                    .into_iter()
                    .filter(|title| {
                        title.to_lowercase().contains(&needle)
                            || page.label(s).to_lowercase().contains(&needle)
                    })
                    .collect();
                (!hits.is_empty()).then_some((page, hits))
            })
            .collect();
        if groups.is_empty() {
            let dim = settings_dim(&ui.theme());
            ui.container(
                Style::row()
                    .w_fill()
                    .h(SETTINGS_ROW)
                    .items_center()
                    .px(SETTINGS_INSET),
            )
            .children(|ui| {
                ui.text(s.settings_no_results)
                    .text_size(13.0)
                    .text_color(dim);
            });
            return;
        }
        let t = ui.theme();
        let hover = settings_hover(&t);
        let mut chosen: Option<SettingsPage> = None;
        for (page, hits) in groups {
            settings_group(ui, page.label(s), |ui| {
                for (index, title) in hits.iter().enumerate() {
                    if index > 0 {
                        settings_divider(ui);
                    }
                    let row = ui
                        .container(
                            Style::row()
                                .w_fill()
                                .h(SETTINGS_ROW)
                                .items_center()
                                .gap(10.0)
                                .px(SETTINGS_INSET),
                        )
                        .hover(|style| style.bg(hover))
                        .children_with_response(|ui| {
                            ui.text(*title)
                                .text_size(13.0)
                                .text_color(t.foreground)
                                .w_fill();
                            ui.icon(IconName::ChevronRight)
                                .size(14.0)
                                .text_color(settings_dim(&t));
                        })
                        .1;
                    if row.clicked() {
                        chosen = Some(page);
                    }
                }
            });
        }
        if let Some(page) = chosen {
            self.settings_page = page;
            self.settings_search.clear();
            ui.request_repaint();
        }
    }

    fn settings_preset_grid(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let lang = self.lang();
        let dark = ui.theme().is_dark();
        let style = self.store.settings.style.clone();
        let current = style.preset;
        let mut chosen: Option<StylePreset> = None;
        let (win_w, _) = ui.window_size();
        let body_w = (win_w - SETTINGS_NAV_W - 1.0 - SETTINGS_PAD * 2.0).max(0.0);
        let inner_w = (body_w - SETTINGS_INSET * 2.0).max(0.0);
        let gap = 12.0;
        let tile_w = ((inner_w - 3.0 * gap) / 4.0).floor().max(64.0);
        let tile_h = (tile_w * 0.625).round() + 24.0;
        let current_palette = style::current_palette(&self.store.settings, &self.themes, dark);
        let entries: Vec<(StylePreset, &'static str, theme::Palette)> = StylePreset::CURATED
            .iter()
            .map(|&preset| {
                (
                    preset,
                    i18n::preset_name(lang, preset),
                    style::preset_palette(preset, dark).unwrap_or(current_palette),
                )
            })
            .collect();
        settings_group(ui, s.settings_group_presets, |ui| {
            ui.container(
                Style::column()
                    .w_fill()
                    .px(SETTINGS_INSET)
                    .py(14.0)
                    .gap(13.0),
            )
            .children(|ui| {
                for row in entries.chunks(4) {
                    ui.row().w_fill().gap(gap).children(|ui| {
                        for (preset, name, palette) in row {
                            let selected = current == *preset;
                            let tile = art::preset_tile(
                                ui, *preset, *palette, name, tile_w, tile_h, selected,
                            );
                            if (tile.clicked()
                                || ui.key_pressed_on(&tile, Key::Space)
                                || ui.key_pressed_on(&tile, Key::Enter))
                                && !selected
                            {
                                chosen = Some(*preset);
                            }
                        }
                    });
                }
            });
        });
        if let Some(preset) = chosen {
            style::apply_preset(&mut self.store.settings, preset);
            self.apply_themes(ui);
            self.persist();
            ui.request_repaint();
        }
    }

    fn settings_panels_controls(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let style = self.store.settings.style.clone();
        let mut detail = style.detail_pane;
        settings_group(ui, s.settings_group_panels, |ui| {
            ui.container(Style::column().w_fill().px(SETTINGS_INSET).py(2.0))
                .children(|ui| {
                    ui.row()
                        .w_fill()
                        .h(44.0)
                        .items_center()
                        .gap(10.0)
                        .children(|ui| {
                            ui.text(s.settings_detail_pane).text_size(13.0).w_fill();
                            ui.switch(&mut detail, "")
                                .aria_label(s.settings_detail_pane)
                                .response();
                        });
                });
        });
        if detail != style.detail_pane {
            self.store.settings.style.detail_pane = detail;
            self.store.settings.style.mark_custom();
            self.persist();
            ui.request_repaint();
        }
    }

    fn settings_backdrop_controls(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let lang = self.lang();
        let style = self.store.settings.style.clone();
        let mut backdrop = style.backdrop;
        let mut strength = style.backdrop_strength;
        let theme_has_visual = self
            .active_theme_pack()
            .is_some_and(|pack| pack.image.is_some() || pack.scene != theme_pack::Scene::None);
        settings_group(ui, s.settings_group_backdrop, |ui| {
            ui.container(
                Style::column()
                    .w_fill()
                    .px(SETTINGS_INSET)
                    .py(10.0)
                    .gap(10.0),
            )
            .children(|ui| {
                ui.segmented(&mut backdrop)
                    .small()
                    .w_fill()
                    .aria_label(s.settings_group_backdrop)
                    .children(|group| {
                        for option in Backdrop::ALL {
                            group.item(option, i18n::backdrop_name(lang, option));
                        }
                    });
                let shows_visual = match backdrop {
                    Backdrop::None => false,
                    Backdrop::SoftLight => true,
                    Backdrop::Theme => theme_has_visual,
                };
                if shows_visual {
                    ui.row().w_fill().items_center().gap(12.0).children(|ui| {
                        ui.text(s.settings_backdrop_strength)
                            .text_size(13.0)
                            .w(96.0);
                        ui.slider(&mut strength, 0..=100)
                            .step(5)
                            .w_fill()
                            .aria_label(s.settings_backdrop_strength);
                        ui.text(format!("{strength}%"))
                            .text_size(12.0)
                            .muted()
                            .tabular_nums(true)
                            .w(36.0);
                    });
                }
            });
        });
        if backdrop != style.backdrop || strength != style.backdrop_strength {
            self.store.settings.style.backdrop = backdrop;
            self.store.settings.style.backdrop_strength = strength.min(100);
            self.store.settings.style.mark_custom();
            self.persist();
            ui.request_repaint();
        }
    }

    /// Floating-island geometry: corner radius, outer margin, gap and inner padding. Shown
    /// only while the floating-island layout is in use on the task list.
    fn settings_island_controls(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let t = ui.theme();
        let style = self.store.settings.style.clone();
        let look = Look::new(&style, t.is_dark());
        let mut radius = look.island_radius(&t) as i32;
        let mut pad = look.island_pad() as i32;
        let mut gap = look.island_gap() as i32;
        let mut inner = look.island_inner_pad() as i32;
        let start_radius = look.island_radius(&t) as i32;
        let start_pad = look.island_pad() as i32;
        let start_gap = look.island_gap() as i32;
        let start_inner = look.island_inner_pad() as i32;
        let row = |ui: &mut Ui<'_>,
                   label: &str,
                   value: &mut i32,
                   range: std::ops::RangeInclusive<i32>| {
            ui.row().w_fill().items_center().gap(12.0).children(|ui| {
                ui.text(label).text_size(13.0).w(96.0);
                ui.slider(value, range).step(1).w_fill().aria_label(label);
                ui.text(format!("{value}"))
                    .text_size(12.0)
                    .muted()
                    .tabular_nums(true)
                    .w(36.0);
            });
        };
        settings_group(ui, s.settings_group_island, |ui| {
            ui.container(
                Style::column()
                    .w_fill()
                    .px(SETTINGS_INSET)
                    .py(10.0)
                    .gap(10.0),
            )
            .children(|ui| {
                row(ui, s.settings_island_radius, &mut radius, 0..=40);
                row(ui, s.settings_island_pad, &mut pad, 0..=30);
                row(ui, s.settings_island_gap, &mut gap, 0..=30);
                row(ui, s.settings_island_inner_pad, &mut inner, 4..=36);
            });
        });
        if radius != start_radius || pad != start_pad || gap != start_gap || inner != start_inner {
            self.store.settings.style.island_radius = Some(radius as f32);
            self.store.settings.style.island_pad = Some(pad as f32);
            self.store.settings.style.island_gap = Some(gap as f32);
            self.store.settings.style.island_inner_pad = Some(inner as f32);
            self.store.settings.style.mark_custom();
            self.persist();
            ui.request_repaint();
        }
    }

    fn settings_skin_grid(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let lang = self.lang();
        let dark = ui.theme().is_dark();
        let current = self.store.settings.style.skin;
        let palette = style::current_palette(&self.store.settings, &self.themes, dark);
        let mut chosen: Option<UiSkin> = None;
        let mut toggle_more = false;
        let more_open = self.settings_more_skins_open;
        let legacy_current = UiSkin::LEGACY.contains(&current);
        let (win_w, _) = ui.window_size();
        let body_w = (win_w - SETTINGS_NAV_W - 1.0 - SETTINGS_PAD * 2.0).max(0.0);
        let inner_w = (body_w - SETTINGS_INSET * 2.0).max(0.0);
        let gap = 12.0;
        let tile_w = ((inner_w - 2.0 * gap) / 3.0).floor().max(72.0);
        let tile_h = (tile_w * 0.625).round() + 24.0;
        settings_group(ui, s.settings_group_skin, |ui| {
            ui.container(
                Style::column()
                    .w_fill()
                    .px(SETTINGS_INSET)
                    .py(14.0)
                    .gap(12.0),
            )
            .children(|ui| {
                for row in UiSkin::MAIN.chunks(3) {
                    ui.row().w_fill().gap(gap).children(|ui| {
                        for &skin in row {
                            let selected = current == skin;
                            let name = i18n::ui_skin_name(lang, skin);
                            let tile =
                                art::skin_tile(ui, palette, skin, name, tile_w, tile_h, selected);
                            if (tile.clicked()
                                || ui.key_pressed_on(&tile, Key::Space)
                                || ui.key_pressed_on(&tile, Key::Enter))
                                && !selected
                            {
                                chosen = Some(skin);
                            }
                        }
                    });
                }
                ui.container(
                    Style::default()
                        .w_fill()
                        .h(1.0)
                        .bg(settings_separator(&ui.theme())),
                );
                ui.row().w_fill().items_center().gap(8.0).children(|ui| {
                    let more_label = s.settings_more_materials;
                    let button = ui
                        .button(more_label)
                        .icon(if more_open {
                            IconName::ChevronUp
                        } else {
                            IconName::ChevronDown
                        })
                        .ghost()
                        .small()
                        .w_fill()
                        .aria_label(more_label)
                        .response();
                    if button.clicked() {
                        toggle_more = true;
                    }
                    if legacy_current {
                        ui.text(i18n::ui_skin_name(lang, current))
                            .text_size(11.5)
                            .muted();
                    }
                });
                if more_open {
                    for row in UiSkin::LEGACY.chunks(3) {
                        ui.row().w_fill().gap(gap).children(|ui| {
                            for &skin in row {
                                let selected = current == skin;
                                let name = i18n::ui_skin_name(lang, skin);
                                let tile = art::skin_tile(
                                    ui, palette, skin, name, tile_w, tile_h, selected,
                                );
                                if (tile.clicked()
                                    || ui.key_pressed_on(&tile, Key::Space)
                                    || ui.key_pressed_on(&tile, Key::Enter))
                                    && !selected
                                {
                                    chosen = Some(skin);
                                }
                            }
                        });
                    }
                }
            });
        });
        if toggle_more {
            self.settings_more_skins_open = !more_open;
            ui.request_repaint();
        }
        if let Some(skin) = chosen {
            self.store.settings.set_skin(skin);
            self.store.settings.style.mark_custom();
            self.apply_themes(ui);
            self.persist();
            ui.request_repaint();
        }
    }

    fn settings_general(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        settings_group(ui, s.settings_group_interface, |ui| {
            settings_row(ui, false, s.setting_language, "", |ui| {
                let before = self.store.settings.lang;
                ui.segmented(&mut self.store.settings.lang)
                    .small()
                    .aria_label(s.setting_language)
                    .children(|group| {
                        group.item(Lang::Zh, s.lang_zh);
                        group.item(Lang::En, s.lang_en);
                    });
                if self.store.settings.lang != before {
                    match self.store.settings.lang {
                        Lang::Zh => ui.set_locale(Locale::zh_cn()),
                        Lang::En => ui.set_locale(Locale::en()),
                    }
                    tray::set_language(self.store.settings.lang);
                    self.tray_lang = Some(self.store.settings.lang);
                    self.persist();
                    ui.request_repaint();
                }
            });
        });
        settings_group(ui, s.settings_group_window, |ui| {
            settings_row(ui, false, s.setting_close_action, "", |ui| {
                let before = self.store.settings.close_action;
                ui.segmented(&mut self.store.settings.close_action)
                    .small()
                    .aria_label(s.setting_close_action)
                    .children(|group| {
                        group.item(CloseAction::MinimizeToTray, s.close_minimize_tray);
                        group.item(CloseAction::Quit, s.close_quit);
                    });
                if self.store.settings.close_action != before {
                    self.persist();
                    ui.request_repaint();
                }
            });
        });
    }

    fn settings_theme_packs(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let lang = self.lang();
        let dark = ui.theme().is_dark();
        let default_palette = theme::palette_for(
            &self.store.settings.theme_light,
            &self.store.settings.theme_dark,
            dark,
        );
        let current = self.store.settings.theme.clone();
        let mut entries: Vec<ThemePack> = theme_pack::builtins().to_vec();
        entries.extend(self.themes.iter().cloned());
        let (win_w, _) = ui.window_size();
        let body_w = (win_w - SETTINGS_NAV_W - 1.0 - SETTINGS_PAD * 2.0).max(0.0);
        let inner_w = (body_w - SETTINGS_INSET * 2.0).max(0.0);
        let gap = 12.0;
        let tile_w = ((inner_w - 2.0 * gap) / 3.0).floor().max(96.0);
        let preview_h = (tile_w * 0.56).round().max(52.0);
        let tile_h = preview_h + 34.0;
        let mut chosen: Option<String> = None;
        settings_group(ui, s.settings_group_themes, |ui| {
            ui.container(
                Style::column()
                    .w_fill()
                    .px(SETTINGS_INSET)
                    .py(14.0)
                    .gap(gap),
            )
            .children(|ui| {
                for row in entries.chunks(3) {
                    ui.row().w_fill().gap(gap).children(|ui| {
                        for pack in row {
                            let name = pack.name(lang).to_string();
                            let selected = current.as_deref() == Some(pack.id.as_str());
                            let tile = theme_pack_tile(
                                ui,
                                Some(pack.clone()),
                                dark,
                                &default_palette,
                                &name,
                                tile_w,
                                tile_h,
                                selected,
                            );
                            if (tile.clicked()
                                || ui.key_pressed_on(&tile, Key::Space)
                                || ui.key_pressed_on(&tile, Key::Enter))
                                && !selected
                            {
                                chosen = Some(pack.id.clone());
                            }
                        }
                    });
                }
            });
        });
        if let Some(choice) = chosen {
            self.store.settings.theme = Some(choice);
            self.store.settings.style.mark_custom();
            self.apply_themes(ui);
            self.persist();
            ui.request_repaint();
        }
    }

    fn settings_appearance(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        // The primary choice: a complete style in one click.
        self.settings_preset_grid(ui);

        // Light / dark / follow system.
        settings_group(ui, s.settings_group_theme, |ui| {
            settings_row(ui, false, s.setting_theme, "", |ui| {
                let before = self.store.settings.mode;
                ui.segmented(&mut self.store.settings.mode)
                    .small()
                    .aria_label(s.setting_theme)
                    .children(|group| {
                        group.item(ThemeMode::System, s.mode_system);
                        group.item(ThemeMode::Light, s.mode_light);
                        group.item(ThemeMode::Dark, s.mode_dark);
                    });
                if self.store.settings.mode != before {
                    let mode = self.store.settings.mode;
                    self.apply_mode(ui, mode);
                    self.persist();
                }
            });
        });

        // Everything else lives behind one disclosure so the page stays calm.
        let open = self.settings_advanced_open;
        let t = ui.theme();
        let dim = settings_dim(&t);
        let style = self.store.settings.style.clone();
        let custom = style.preset == StylePreset::Custom;
        let mut toggle = false;
        let mut reset = false;
        ui.container(
            Style::column()
                .w_fill()
                .rounded(SETTINGS_RADIUS_CARD)
                .bg(settings_group_bg(&t)),
        )
        .children(|ui| {
            ui.container(
                Style::row()
                    .w_fill()
                    .h(44.0)
                    .items_center()
                    .px(SETTINGS_INSET)
                    .gap(8.0)
                    .rounded(SETTINGS_RADIUS_CARD),
            )
            .hover(|style| style.bg(settings_hover(&t)))
            .children(|ui| {
                let label = s.settings_group_advanced;
                let button = ui
                    .button(label)
                    .icon(if open {
                        IconName::ChevronUp
                    } else {
                        IconName::ChevronDown
                    })
                    .ghost()
                    .small()
                    .w_fill()
                    .aria_label(label)
                    .response();
                if button.clicked() {
                    toggle = true;
                }
                if custom {
                    ui.text(i18n::customized_from(self.lang(), style.base))
                        .text_size(11.5)
                        .text_color(dim)
                        .line_clamp(1);
                    if ui
                        .button(s.settings_reset_preset)
                        .ghost()
                        .small()
                        .aria_label(s.settings_reset_preset)
                        .clicked()
                    {
                        reset = true;
                    }
                }
            });
        });
        if toggle {
            self.settings_advanced_open = !open;
            ui.request_repaint();
        }
        if reset {
            let base = style.base;
            style::apply_preset(&mut self.store.settings, base);
            self.apply_themes(ui);
            self.persist();
            ui.request_repaint();
        }
        if !self.settings_advanced_open {
            return;
        }

        // Advanced: compose the look yourself. Page switching and the list/board layout
        // live on the pages themselves, so only appearance controls remain here.
        if self.store.settings.style.layout == Layout::Bento {
            self.settings_island_controls(ui);
        }
        self.settings_panels_controls(ui);
        self.settings_backdrop_controls(ui);
        self.settings_skin_grid(ui);
        self.settings_palette_controls(ui);
        if self.store.settings.theme.is_some() {
            self.settings_theme_packs(ui);
        }
    }

    /// Colour source plus, for the default Winc palette, the accent override. Light/dark Winc
    /// palettes come from the style presets, so there are no separate theme grids here.
    fn settings_palette_controls(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let uses_pack = self.store.settings.theme.is_some();
        let mut pack_source = uses_pack;
        let lang = self.lang();
        let dark = ui.theme().is_dark();
        let dim = settings_dim(&ui.theme());
        let mut picked: Option<Option<Accent>> = None;
        settings_group(ui, s.settings_group_palette, |ui| {
            settings_row(ui, false, s.setting_palette_source, "", |ui| {
                ui.segmented(&mut pack_source)
                    .small()
                    .aria_label(s.setting_palette_source)
                    .children(|group| {
                        group.item(false, s.palette_default);
                        group.item(true, s.palette_packs);
                    });
            });
            if !uses_pack {
                settings_divider(ui);
                settings_row(ui, false, s.setting_accent, "", |ui| {
                    let following = self.store.settings.accent_override.is_none();
                    let mut follow = ui
                        .button(s.accent_theme_default)
                        .ghost()
                        .small()
                        .aria_label(s.accent_theme_default);
                    if following {
                        follow = follow.icon(IconName::Check);
                    }
                    if follow.clicked() && !following {
                        picked = Some(None);
                    }
                    for accent in Accent::ALL {
                        let selected = self.store.settings.accent_override == Some(accent);
                        let name = i18n::accent_name(lang, accent);
                        let swatch = art::swatch(ui, Color::hex(accent.rgb(dark)), selected, name);
                        if (swatch.clicked()
                            || ui.key_pressed_on(&swatch, Key::Space)
                            || ui.key_pressed_on(&swatch, Key::Enter))
                            && !selected
                        {
                            picked = Some(Some(accent));
                        }
                    }
                    if let Some(accent) = self.store.settings.accent_override {
                        ui.row().pl(4.0).children(|ui| {
                            ui.text(i18n::accent_name(lang, accent))
                                .text_size(12.0)
                                .text_color(dim);
                        });
                    }
                });
            }
        });
        if pack_source != uses_pack {
            if pack_source {
                self.store.settings.theme =
                    theme_pack::builtins().first().map(|pack| pack.id.clone());
            } else {
                self.store.settings.theme = None;
            }
            self.store.settings.style.mark_custom();
            self.apply_themes(ui);
            self.persist();
            ui.request_repaint();
        }
        if let Some(accent) = picked {
            self.store.settings.accent_override = accent;
            self.store.settings.style.mark_custom();
            self.apply_themes(ui);
            self.persist();
            ui.request_repaint();
        }
    }

    fn settings_ai(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let lang = self.lang();
        let t = ui.theme();
        let mut start = false;
        let mut restore_url = false;
        let mut restore_key = false;
        let mut restore_model = false;
        let changed_url = self.ai_field_changed(AiField::Url);
        let changed_key = self.ai_field_changed(AiField::Key);
        let changed_model = self.ai_field_changed(AiField::Model);

        settings_group(ui, s.settings_group_api, |ui| {
            settings_row(
                ui,
                true,
                s.settings_ai_provider,
                s.settings_ai_provider_desc,
                |ui| {
                    let current = self.store.settings.ai.provider;
                    let mut local = t;
                    local.foreground = t.muted_foreground;
                    local.control_height_sm = SETTINGS_CONTROL_H;
                    local.radius = SETTINGS_RADIUS_ROW;
                    local.muted = settings_hover(&t);
                    let trigger = ui.with_theme(local, |ui| {
                        ui.button(i18n::provider_name(lang, current))
                            .ghost()
                            .small()
                            .icon_end(IconName::ChevronUpDown)
                            .response()
                    });
                    let mut chosen: Option<AiProvider> = None;
                    ui.dropdown_menu(&trigger).children(|ui| {
                        for provider in AiProvider::ALL {
                            let item = ui.menu_item(i18n::provider_name(lang, provider));
                            let item = if provider == current {
                                item.icon(IconName::Check)
                            } else {
                                item
                            };
                            if item.clicked() {
                                chosen = Some(provider);
                            }
                        }
                    });
                    if let Some(provider) = chosen {
                        self.choose_ai_provider(provider);
                    }
                },
            );
            settings_divider(ui);
            if settings_row_reset(
                ui,
                true,
                s.settings_ai_url,
                s.settings_ai_url_desc,
                s.ai_restore_default,
                changed_url,
                |ui| self.ai_field_control(ui, AiField::Url),
            ) {
                restore_url = true;
            }
            settings_divider(ui);
            if settings_row_reset(
                ui,
                true,
                s.settings_ai_key,
                s.settings_ai_key_desc,
                s.ai_restore_default,
                changed_key,
                |ui| self.ai_field_control(ui, AiField::Key),
            ) {
                restore_key = true;
            }
            settings_divider(ui);
            if settings_row_reset(
                ui,
                true,
                s.settings_ai_model,
                s.settings_ai_model_desc,
                s.ai_restore_default,
                changed_model,
                |ui| self.ai_field_control(ui, AiField::Model),
            ) {
                restore_model = true;
            }
        });
        if restore_url {
            self.restore_ai_default(AiField::Url);
        }
        if restore_key {
            self.restore_ai_default(AiField::Key);
        }
        if restore_model {
            self.restore_ai_default(AiField::Model);
        }

        let state = self.ai_test.clone();
        let running = matches!(state, AiTestState::Running);
        settings_group(ui, s.settings_group_ai_test, |ui| {
            settings_row(
                ui,
                true,
                s.settings_ai_test_button,
                s.settings_ai_test_desc,
                |ui| {
                    if settings_action_button(ui, s.settings_ai_test_action, running, running) {
                        start = true;
                    }
                },
            );
            match &state {
                AiTestState::Idle => {}
                AiTestState::Running => {
                    settings_divider(ui);
                    ui.row()
                        .w_fill()
                        .h(SETTINGS_ROW)
                        .items_center()
                        .gap(8.0)
                        .px(SETTINGS_INSET)
                        .children(|ui| {
                            ui.spinner().size(15.0);
                            ui.text(s.settings_ai_testing)
                                .text_size(12.0)
                                .text_color(settings_dim(&t));
                        });
                }
                AiTestState::Success { status, millis } => {
                    settings_divider(ui);
                    ui.row()
                        .w_fill()
                        .h(SETTINGS_ROW)
                        .items_center()
                        .gap(8.0)
                        .px(SETTINGS_INSET)
                        .children(|ui| {
                            ui.icon(IconName::Success).size(15.0).text_color(t.success);
                            ui.text(i18n::ai_test_ok(lang, *status, *millis))
                                .text_size(12.0)
                                .text_color(t.success)
                                .w_fill();
                        });
                }
                AiTestState::Failed(message) => {
                    settings_divider(ui);
                    ui.row()
                        .w_fill()
                        .h(SETTINGS_ROW)
                        .items_center()
                        .gap(8.0)
                        .px(SETTINGS_INSET)
                        .children(|ui| {
                            ui.icon(IconName::Alert).size(15.0).text_color(t.danger);
                            ui.text(i18n::ai_test_failed(lang, message))
                                .text_size(12.0)
                                .text_color(t.danger)
                                .w_fill();
                        });
                }
            }
        });
        if start {
            self.start_ai_test(ui);
        }
    }

    fn settings_data(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let t = ui.theme();
        let completed = self.store.tasks.iter().filter(|task| task.done).count();
        let mut ask_clear = false;
        settings_group(ui, s.settings_group_data, |ui| {
            settings_row(ui, false, s.settings_storage, "", |ui| {
                let location = self
                    .storage
                    .as_ref()
                    .map_or_else(|| "—".to_string(), |path| path.display().to_string());
                ui.text(location)
                    .text_size(13.0)
                    .text_color(settings_dim(&t));
            });
            settings_divider(ui);
            settings_row(ui, false, s.settings_clear_row, "", |ui| {
                let label = format!("{} ({completed})", s.clear_completed_confirm);
                if settings_action_button(ui, &label, false, completed == 0) {
                    ask_clear = true;
                }
            });
        });
        if ask_clear {
            self.clearing_completed = true;
            ui.open_dialog("clear-completed");
        }
    }

    fn settings_shortcuts(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        settings_group(ui, s.group_tasks, |ui| {
            shortcut_row(ui, s.shortcut_new, &[&Shortcut::command('n').to_string()]);
            settings_divider(ui);
            shortcut_row(
                ui,
                s.shortcut_new_details,
                &[&Shortcut::command('n').shift().to_string()],
            );
            settings_divider(ui);
            shortcut_row(
                ui,
                s.shortcut_search,
                &[&Shortcut::command('f').to_string()],
            );
            settings_divider(ui);
            shortcut_row(ui, s.shortcut_clear_quick, &["Esc"]);
            settings_divider(ui);
            shortcut_row(ui, s.shortcut_clear_search, &["Esc"]);
        });
        settings_group(ui, s.group_navigation, |ui| {
            let rows = [
                (s.view_all, Shortcut::command('1')),
                (s.view_today, Shortcut::command('2')),
                (s.view_upcoming, Shortcut::command('3')),
                (s.view_completed, Shortcut::command('4')),
                (s.view_projects, Shortcut::command('5')),
            ];
            for (index, (label, key)) in rows.into_iter().enumerate() {
                if index > 0 {
                    settings_divider(ui);
                }
                shortcut_row(ui, label, &[&key.to_string()]);
            }
        });
        settings_group(ui, s.group_general, |ui| {
            shortcut_row(ui, s.palette_title, &[&Shortcut::command('k').to_string()]);
            settings_divider(ui);
            shortcut_row(ui, s.shortcut_undo, &[&Shortcut::command('z').to_string()]);
            settings_divider(ui);
            shortcut_row(
                ui,
                s.shortcut_settings,
                &[&Shortcut::command(',').to_string()],
            );
        });
    }

    fn settings_about(&mut self, ui: &mut Ui<'_>) {
        let s = self.strings();
        let t = ui.theme();
        let version = env!("CARGO_PKG_VERSION");
        let dim = settings_dim(&t);
        // Product block: 20 top, 64 icon, 10 gap, 28 name, 2 gap, 24 version, 16 bottom = 164.
        ui.column()
            .w_fill()
            .items_center()
            .pt(20.0)
            .pb(16.0)
            .gap(0.0)
            .children(|ui| {
                ui.image(app_icon()).w(SETTINGS_LOGO).h(SETTINGS_LOGO);
                ui.container(
                    Style::row()
                        .w_fill()
                        .h(28.0)
                        .mt(10.0)
                        .items_center()
                        .justify_center(),
                )
                .children(|ui| {
                    ui.text("Tock").text_size(20.0).text_color(t.foreground);
                });
                ui.container(
                    Style::row()
                        .w_fill()
                        .h(24.0)
                        .mt(2.0)
                        .items_center()
                        .justify_center(),
                )
                .children(|ui| {
                    ui.text(format!("{} {version}", s.about_version))
                        .text_size(13.0)
                        .text_color(dim);
                });
            });
        settings_group(ui, s.settings_group_app, |ui| {
            settings_row(ui, false, s.about_built_with, "", |ui| {
                ui.text(s.about_built_with_value)
                    .text_size(13.0)
                    .text_color(dim);
            });
            settings_divider(ui);
            settings_row(ui, false, s.about_rendering, "", |ui| {
                ui.text(s.about_rendering_value)
                    .text_size(13.0)
                    .text_color(dim);
            });
            settings_divider(ui);
            settings_row(ui, false, s.settings_storage, "", |ui| {
                let location = self
                    .storage
                    .as_ref()
                    .map_or_else(|| "—".to_string(), |path| path.display().to_string());
                ui.text(location).text_size(12.0).mono().text_color(dim);
            });
        });
        // Legal line at the bottom, centred like Winc's About page.
        ui.container(
            Style::row()
                .w_fill()
                .pt(SETTINGS_FOOTER_GAP - SETTINGS_GROUP_GAP)
                .justify_center(),
        )
        .children(|ui| {
            ui.text(s.about_legal).text_size(12.0).text_color(dim);
        });
    }
}

impl Tock {
    fn confirm_dialogs(&mut self, ui: &mut Ui<'_>) {
        let lang = self.lang();
        let s = self.strings();

        if let Some(id) = self.deleting_project {
            let name = self.store.project_name(id).to_string();
            let count = self
                .store
                .tasks
                .iter()
                .filter(|task| task.project == id)
                .count();
            let confirmed = ui
                .alert_dialog("delete-project", i18n::delete_project_title(lang, &name))
                .description(i18n::delete_project_body(lang, count))
                .cancel(s.cancel)
                .confirm(s.delete)
                .danger()
                .confirmed();
            if confirmed {
                self.deleting_project = None;
                self.delete_project(ui, id);
            } else if ui.dialog_dismissed("delete-project") {
                self.deleting_project = None;
            }
        }

        if self.clearing_completed {
            let count = self.store.tasks.iter().filter(|task| task.done).count();
            let confirmed = ui
                .alert_dialog("clear-completed", s.clear_completed_title)
                .description(i18n::clear_completed_body(lang, count))
                .cancel(s.cancel)
                .confirm(s.clear_completed_confirm)
                .danger()
                .confirmed();
            if confirmed {
                self.clearing_completed = false;
                self.clear_completed(ui);
            } else if ui.dialog_dismissed("clear-completed") {
                self.clearing_completed = false;
            }
        }

        if let Some(dialog) = self.plugin_dialogs.front().cloned() {
            let confirm = dialog
                .confirm
                .as_deref()
                .filter(|label| !label.trim().is_empty())
                .unwrap_or(s.plugin_ok);
            let title = if dialog.title.trim().is_empty() {
                "Tock"
            } else {
                dialog.title.trim()
            };
            let confirmed = ui
                .alert_dialog("plugin-dialog", title)
                .description(dialog.message)
                .confirm(confirm)
                .confirmed();
            if confirmed || ui.dialog_dismissed("plugin-dialog") {
                self.plugin_dialogs.pop_front();
                if !self.plugin_dialogs.is_empty() {
                    ui.open_dialog("plugin-dialog");
                    ui.request_repaint();
                }
            }
        }
    }
}

/// Opens an http(s) or mailto link with the system's default handler.
fn open_external_url(url: &str) -> bool {
    let url = url.trim();
    if !(url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:")) {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(url).spawn().is_ok()
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .is_ok()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn importing_a_zip_pet_saves_selects_and_avoids_bundled_ids() {
        let dir = std::env::temp_dir().join(format!("tock-app-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("upload.zip");
        let bundled = &pet_sheet::CURATED_PETS[0];
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file("pet.json", options).unwrap();
            let json = r#"{"id":"clay-fox","nameZh":"我的黏土狐","summaryZh":"自定义版本"}"#;
            zip.write_all(json.as_bytes()).unwrap();
            zip.start_file("spritesheet.webp", options).unwrap();
            zip.write_all(bundled.bytes).unwrap();
            zip.finish().unwrap();
        }
        let data_path = dir.join("tock.json");
        let store = Store::seed(Date::today(), crate::app::unix_now());
        store.save(&data_path).unwrap();
        let mut app = Tock::new(store, Some(data_path.clone()));
        let name = app.install_zip_pet(&zip_path).unwrap();
        assert_eq!(name, "我的黏土狐");
        let saved = Store::load(&data_path).unwrap();
        assert_eq!(saved.settings.pet.sprite.as_deref(), Some("my-clay-fox"));
        let installed = saved
            .installed_pets
            .iter()
            .find(|pet| pet.id == "my-clay-fox")
            .expect("installed pet listed");
        assert_eq!(installed.name, "我的黏土狐");
        assert_eq!(installed.version, 2);
        assert_eq!(installed.file, "my-clay-fox.webp");
        assert!(dir.join("pets/my-clay-fox.webp").exists());
        // Selecting a built-in character clears the sprite choice.
        app.store.settings.pet.sprite = None;
        assert!(app.active_sprite().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
