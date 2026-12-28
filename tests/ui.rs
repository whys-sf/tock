//! End-to-end checks of the interface, driven through the accessibility tree the way a
//! person uses it: finding widgets by role and name, clicking them and typing.

use std::path::PathBuf;

use cpui::{App, Date, Key, Shortcut, Ui};
use cpui_test::{Harness, Role, Setup};
use tock::app::{Tock, keymap, unix_now};
use tock::model::{Priority, Store, View};
use tock::settings::{Accent, AiProvider, CloseAction, Lang, ThemeMode};

fn harness_with(mut store: Store, storage: Option<PathBuf>) -> Harness<Tock> {
    store.settings.lang = Lang::En;
    let mut harness = Harness::with(
        Setup::new()
            .size(1080, 744)
            .theme(tock::theme::theme("winc-paper")),
        Tock::new(store, storage),
    );
    harness.ctx.set_keymap(keymap());
    harness.ctx.set_locale(cpui::Locale::en());
    harness.frame();
    harness
}

fn app() -> Harness<Tock> {
    harness_with(Store::seed(Date::today(), unix_now()), None)
}

/// Renders only the settings child window, so tests can drive its pages directly.
struct SettingsProbe(Tock);

impl App for SettingsProbe {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.0.ui_settings(ui);
    }
}

fn settings_with(mut store: Store, storage: Option<PathBuf>) -> Harness<SettingsProbe> {
    store.settings.lang = Lang::En;
    let mut h = Harness::with(
        Setup::new()
            .size(800, 560)
            .theme(tock::theme::theme("winc-paper")),
        SettingsProbe(Tock::new(store, storage)),
    );
    h.ctx.set_keymap(keymap());
    h.ctx.set_locale(cpui::Locale::en());
    h.frame();
    h
}

fn settings_app() -> Harness<SettingsProbe> {
    settings_with(Store::seed(Date::today(), unix_now()), None)
}

/// Renders only the floating pet window, so tests can drive it directly.
struct PetProbe(Tock);

impl App for PetProbe {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.0.ui_pet(ui);
    }
}

fn pet_harness(mut store: Store) -> Harness<PetProbe> {
    store.settings.lang = Lang::En;
    let mut harness = Harness::with(
        Setup::new()
            .size(396, 300)
            .theme(tock::theme::theme("winc-paper")),
        PetProbe(Tock::new(store, None)),
    );
    harness.ctx.set_keymap(keymap());
    harness.ctx.set_locale(cpui::Locale::en());
    harness.frame();
    harness
}

fn temp_file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tock-ui-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("tock.json")
}

fn task_titled<'a>(harness: &'a Harness<Tock>, title: &str) -> &'a tock::model::Task {
    harness
        .app
        .store()
        .tasks
        .iter()
        .find(|task| task.title == title)
        .unwrap_or_else(|| panic!("no task titled {title:?}"))
}

fn quick_add_center(harness: &Harness<Tock>) -> (f32, f32) {
    harness
        .all(Role::TextInput)
        .into_iter()
        .find(|input| input.name() == Some("Quick add a task"))
        .expect("quick add input")
        .center()
}

#[test]
fn quick_add_creates_tasks_and_keeps_the_caret_ready() {
    let mut h = app();
    let before = h.app.store().tasks.len();
    h.click_at(quick_add_center(&h));
    h.type_text("Buy flowers");
    h.key(Key::Enter);
    h.frame();

    let store = h.app.store();
    assert_eq!(store.tasks.len(), before + 1);
    assert_eq!(store.tasks[0].title, "Buy flowers");
    assert_eq!(store.tasks[0].project, 1, "defaults to the first project");
    assert_eq!(store.tasks[0].due, None);
    assert_eq!(store.tasks[0].priority, Priority::None);
    assert!(h.find(Role::Label, "Buy flowers").is_some());

    // The field keeps focus and is empty again, so a second task is just as quick.
    h.type_text("Water the plants");
    h.key(Key::Enter);
    h.frame();
    assert_eq!(h.app.store().tasks.len(), before + 2);
    assert_eq!(h.app.store().tasks[0].title, "Water the plants");
    assert_eq!(h.app.store().tasks[1].title, "Buy flowers");
}

#[test]
fn quick_add_ignores_blank_titles() {
    let mut h = app();
    let before = h.app.store().tasks.len();
    h.click_at(quick_add_center(&h));
    h.type_text("   ");
    h.key(Key::Enter);
    h.frame();
    assert_eq!(h.app.store().tasks.len(), before);
}

#[test]
fn quick_add_in_today_view_is_due_today() {
    let mut h = app();
    h.shortcut(Shortcut::command('2'));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Today);

    h.click_at(quick_add_center(&h));
    h.type_text("Call the dentist");
    h.key(Key::Enter);
    h.frame();
    let task = task_titled(&h, "Call the dentist");
    assert_eq!(task.due, Some(Date::today()));
    assert!(h.find(Role::CheckBox, "Call the dentist").is_some());
}

#[test]
fn quick_add_in_a_project_view_goes_to_that_project() {
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.view = View::Project(3);
    let mut h = harness_with(store, None);
    h.click_at(quick_add_center(&h));
    h.type_text("Review notes");
    h.key(Key::Enter);
    h.frame();
    let task = task_titled(&h, "Review notes");
    assert_eq!(task.project, 3);
    assert_eq!(task.due, None);
    assert!(h.find(Role::CheckBox, "Review notes").is_some());
}

#[test]
fn shortcuts_focus_the_right_fields() {
    let mut h = app();
    // Command+N focuses quick add; typing goes straight into it.
    h.shortcut(Shortcut::command('n'));
    h.settle();
    h.type_text("From the keyboard");
    h.key(Key::Enter);
    h.frame();
    assert!(
        h.app
            .store()
            .tasks
            .iter()
            .any(|t| t.title == "From the keyboard")
    );

    // Command+F focuses search; typing filters.
    h.shortcut(Shortcut::command('f'));
    h.settle();
    h.type_text("周报");
    h.settle();
    assert!(h.find(Role::Label, "Search").is_some());
    assert!(h.find(Role::CheckBox, "给团队发周报").is_some());
    assert!(h.find(Role::CheckBox, "预约年度体检").is_none());
}

#[test]
fn checking_a_task_completes_it_and_moves_it_to_completed() {
    let mut h = app();
    h.click(Role::CheckBox, "给团队发周报");
    h.settle();
    let task = task_titled(&h, "给团队发周报");
    assert!(task.done);
    assert_eq!(task.completed_on, Some(Date::today()));
    assert!(task.completed_at > 0);
    // It left the open list...
    assert!(h.find(Role::CheckBox, "给团队发周报").is_none());
    // ...and is listed under Completed.
    h.shortcut(Shortcut::command('4'));
    h.settle();
    assert!(h.find(Role::CheckBox, "给团队发周报").is_some());
    // Completing it again reopens it.
    h.click(Role::CheckBox, "给团队发周报");
    h.settle();
    let task = task_titled(&h, "给团队发周报");
    assert!(!task.done);
    assert_eq!(task.completed_at, 0);
    assert!(h.find(Role::CheckBox, "给团队发周报").is_none());
    h.shortcut(Shortcut::command('1'));
    h.settle();
    assert!(h.find(Role::CheckBox, "给团队发周报").is_some());
}

#[test]
fn deleting_from_the_row_shows_a_toast_that_can_undo() {
    let mut h = app();
    let before = h.app.store().tasks.len();
    // Hovering brings the row's delete button into view; it is always in the tree.
    h.move_to((620.0, 220.0));
    h.settle();
    let trash = h
        .all(Role::Button)
        .into_iter()
        .find(|b| b.name() == Some("Delete task"))
        .expect("a delete button on the row");
    h.click_at(trash.center());
    h.settle();

    assert_eq!(h.app.store().tasks.len(), before - 1);
    assert!(
        h.app
            .store()
            .tasks
            .iter()
            .all(|t| t.title != "给团队发周报")
    );
    assert!(h.find(Role::Label, "Deleted “给团队发周报”").is_some());

    h.click(Role::Button, "Undo");
    h.settle();
    assert_eq!(h.app.store().tasks.len(), before);
    assert_eq!(h.app.store().tasks[0].title, "给团队发周报");
    let task = task_titled(&h, "给团队发周报");
    assert_eq!(task.priority, Priority::High);
    assert_eq!(task.due, Some(Date::today().add_days(-1)));
}

#[test]
fn command_z_undoes_a_removal_but_not_while_typing() {
    let mut h = app();
    let before = h.app.store().tasks.len();
    h.move_to((620.0, 220.0));
    h.settle();
    let trash = h
        .all(Role::Button)
        .into_iter()
        .find(|b| b.name() == Some("Delete task"))
        .unwrap();
    h.click_at(trash.center());
    h.settle();
    assert_eq!(h.app.store().tasks.len(), before - 1);

    // Focus the quick-add field: Command+Z here belongs to the text field.
    h.click_at(quick_add_center(&h));
    h.type_text("abc");
    h.frame();
    h.shortcut(Shortcut::command('z'));
    h.settle();
    assert_eq!(
        h.app.store().tasks.len(),
        before - 1,
        "the app must not steal undo from a text field"
    );

    // Move focus out of the text field, and the shortcut undoes the removal.
    h.key(Key::Tab);
    h.settle();
    h.shortcut(Shortcut::command('z'));
    h.settle();
    assert_eq!(h.app.store().tasks.len(), before);
    assert!(h.find(Role::Label, "Restored").is_some());
}

#[test]
fn row_context_menu_completes_moves_and_deletes() {
    let mut h = app();
    let label = h.get(Role::Label, "梳理本周工作重点").center();
    h.secondary_click_at(label);
    h.settle();

    // Move to another project through the submenu, which opens on hover.
    let row = h.get(Role::MenuItem, "Move to project").center();
    h.move_to(row);
    h.frame();
    h.click(Role::MenuItem, "学习");
    h.settle();
    assert_eq!(task_titled(&h, "梳理本周工作重点").project, 3);

    // Mark done from the menu.
    let label = h.get(Role::Label, "预约年度体检").center();
    h.secondary_click_at(label);
    h.settle();
    h.click(Role::MenuItem, "Mark as done");
    h.settle();
    assert!(task_titled(&h, "预约年度体检").done);

    // Delete from the menu.
    let before = h.app.store().tasks.len();
    let label = h.get(Role::Label, "买咖啡豆和燕麦奶").center();
    h.secondary_click_at(label);
    h.settle();
    h.click(Role::MenuItem, "Delete task");
    h.settle();
    assert_eq!(h.app.store().tasks.len(), before - 1);
    assert!(h.find(Role::Label, "Deleted “买咖啡豆和燕麦奶”").is_some());
}

#[test]
fn the_detail_sheet_creates_a_task_with_every_field() {
    let mut h = app();
    let before = h.app.store().tasks.len();
    h.click(Role::Button, "New task");
    h.settle();
    assert!(h.find(Role::Dialog, "New task").is_some());

    h.click(Role::TextInput, "Title");
    h.type_text("Plan the offsite");
    h.click(Role::MultilineTextInput, "Notes");
    h.type_text("Budget first.");
    h.click(Role::RadioButton, "High");
    h.click(Role::Button, "Tomorrow");
    h.click(Role::Button, "Create task");
    h.settle();

    assert!(h.find(Role::Dialog, "New task").is_none());
    assert_eq!(h.app.store().tasks.len(), before + 1);
    let task = &h.app.store().tasks[0];
    assert_eq!(task.title, "Plan the offsite");
    assert_eq!(task.notes, "Budget first.");
    assert_eq!(task.priority, Priority::High);
    assert_eq!(task.due, Some(Date::today().add_days(1)));
    assert_eq!(task.project, 1);
    assert!(h.find(Role::Label, "Plan the offsite").is_some());
}

#[test]
fn the_detail_sheet_keeps_a_task_when_the_title_is_empty() {
    let mut h = app();
    let before = h.app.store().tasks.len();
    h.click(Role::Button, "New task");
    h.settle();
    h.click(Role::Button, "Create task");
    h.settle();
    assert_eq!(h.app.store().tasks.len(), before);
    assert!(h.find(Role::Dialog, "New task").is_some());
    assert!(h.find(Role::Label, "Enter a title.").is_some());

    h.click(Role::TextInput, "Title");
    h.type_text("Now with a title");
    h.click(Role::Button, "Create task");
    h.settle();
    assert_eq!(h.app.store().tasks.len(), before + 1);
    assert!(h.find(Role::Dialog, "New task").is_none());
}

#[test]
fn the_keyboard_opens_the_editor_and_escape_closes_it() {
    let mut h = app();
    h.shortcut(Shortcut::command('n').shift());
    h.settle();
    assert!(h.find(Role::Dialog, "New task").is_some());

    h.key(Key::Escape);
    h.settle();
    assert!(h.find(Role::Dialog, "New task").is_none());

    // Opening again starts from a clean sheet.
    h.click(Role::Button, "New task");
    h.settle();
    let title = h.get(Role::TextInput, "Title");
    assert!(title.node.value().is_none_or(|value| value.is_empty()));
    h.click(Role::Button, "Cancel");
    h.settle();
    assert!(h.find(Role::Dialog, "New task").is_none());
}

#[test]
fn clicking_a_row_opens_it_for_editing_and_save_applies_the_changes() {
    let mut h = app();
    let label = h.get(Role::Label, "给团队发周报").center();
    h.click_at(label);
    h.settle();
    assert!(h.find(Role::Dialog, "Task details").is_some());

    assert_eq!(
        h.get(Role::TextInput, "Title").node.value(),
        Some("给团队发周报")
    );
    h.click(Role::RadioButton, "Low");
    h.click(Role::Button, "Save");
    h.settle();
    assert!(h.find(Role::Dialog, "Task details").is_none());

    let task = task_titled(&h, "给团队发周报");
    assert_eq!(task.priority, Priority::Low);
    assert_eq!(task.title, "给团队发周报");
    assert_eq!(task.notes, "附上本周进展、风险与下周计划。");
    assert!(!task.done);
}

#[test]
fn deleting_from_the_sheet_also_offers_undo() {
    let mut h = app();
    let before = h.app.store().tasks.len();
    let label = h.get(Role::Label, "读完《置身事内》第三章").center();
    h.click_at(label);
    h.settle();
    h.click(Role::Button, "Delete");
    h.settle();
    assert!(h.find(Role::Dialog, "Task details").is_none());
    assert_eq!(h.app.store().tasks.len(), before - 1);
    h.click(Role::Button, "Undo");
    h.settle();
    assert_eq!(h.app.store().tasks.len(), before);
    assert_eq!(task_titled(&h, "读完《置身事内》第三章").project, 3);
}

#[test]
fn shortcut_views_show_the_right_tasks() {
    let mut h = app();

    h.shortcut(Shortcut::command('2'));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Today);
    assert!(
        h.find(Role::CheckBox, "给团队发周报").is_some(),
        "overdue counts as today"
    );
    assert!(h.find(Role::CheckBox, "预约年度体检").is_some());
    assert!(h.find(Role::CheckBox, "准备季度复盘材料").is_none());
    assert!(h.find(Role::CheckBox, "买咖啡豆和燕麦奶").is_none());

    h.shortcut(Shortcut::command('3'));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Upcoming);
    assert!(h.find(Role::CheckBox, "准备季度复盘材料").is_some());
    assert!(h.find(Role::CheckBox, "读完《置身事内》第三章").is_some());
    assert!(h.find(Role::CheckBox, "预约年度体检").is_none());
    // The date heading carries the day, so rows underneath do not repeat it as a chip.
    let today = Date::today();
    let heading = tock::i18n::date_heading(Lang::En, today.add_days(2), today);
    assert!(
        h.find(Role::Label, &heading).is_some(),
        "missing heading {heading:?}"
    );

    h.shortcut(Shortcut::command('4'));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Completed);
    assert!(h.find(Role::CheckBox, "回复设计评审邮件").is_some());
    assert!(h.find(Role::CheckBox, "给团队发周报").is_none());
    // No quick add in the Completed view; clearing completed takes its place.
    assert!(h.find(Role::Button, "Clear completed").is_some());
    assert!(h.find(Role::TextInput, "Quick add a task").is_none());
}

#[test]
fn searching_looks_through_open_and_completed_tasks() {
    let mut h = app();
    h.click_at(
        h.all(Role::TextInput)
            .into_iter()
            .find(|i| i.name() == Some("Search tasks…"))
            .unwrap()
            .center(),
    );
    h.type_text("整理");
    h.settle();
    assert!(h.find(Role::Label, "Search").is_some());
    // The completed task matches and is listed under Completed.
    assert!(h.find(Role::CheckBox, "整理书桌和发票").is_some());
    // "Completed" names both the sidebar view and the group heading now.
    let completed_labels = h
        .all(Role::Label)
        .into_iter()
        .filter(|label| label.name() == Some("Completed"))
        .count();
    assert_eq!(completed_labels, 2);
    assert!(h.find(Role::CheckBox, "给团队发周报").is_none());
    assert!(h.find(Role::Button, "Create task").is_none());
    // No quick-add field while searching.
    assert!(h.find(Role::TextInput, "Quick add a task").is_none());

    let mut h = app();
    h.click_at(
        h.all(Role::TextInput)
            .into_iter()
            .find(|i| i.name() == Some("Search tasks…"))
            .unwrap()
            .center(),
    );
    h.type_text("没有这个任务");
    h.settle();
    assert!(h.find(Role::Label, "No matching tasks").is_some());
    assert!(h.find(Role::Button, "New task").is_some());
}

#[test]
fn the_new_project_dialog_creates_a_project_and_opens_it() {
    let mut h = app();
    h.click(Role::Button, "New project");
    h.settle();
    h.click(Role::TextInput, "Project name");
    h.type_text("Errands");
    h.click(Role::Button, "Create");
    h.settle();

    let list_id = {
        let store = h.app.store();
        let list = store
            .projects
            .iter()
            .find(|l| l.name == "Errands")
            .expect("new list");
        assert_eq!(store.settings.view, View::Project(list.id));
        list.id
    };
    // An empty list view invites the first task.
    assert!(h.find(Role::Label, "Nothing in “Errands” yet").is_some());
    // Quick add targets this list.
    h.click(Role::TextInput, "Quick add a task");
    h.type_text("Pick up parcel");
    h.key(Key::Enter);
    h.frame();
    assert_eq!(task_titled(&h, "Pick up parcel").project, list_id);
    assert!(h.find(Role::CheckBox, "Pick up parcel").is_some());
}

#[test]
fn the_new_project_dialog_needs_a_name() {
    let mut h = app();
    let before = h.app.store().projects.len();
    h.click(Role::Button, "New project");
    h.settle();
    h.click(Role::Button, "Create");
    h.settle();
    assert_eq!(h.app.store().projects.len(), before);
    assert!(h.find(Role::Label, "Enter a project name.").is_some());
    h.key(Key::Escape);
    h.settle();
    assert!(h.find(Role::Label, "Enter a project name.").is_none());
}

/// Scrolls the settings body until the control is safely inside the window.
fn bring_into_view<A: App>(h: &mut Harness<A>, role: Role, name: &str) {
    for _ in 0..140 {
        let Some(node) = h
            .all(role)
            .into_iter()
            .find(|item| item.name() == Some(name))
        else {
            h.scroll_at((500.0, 300.0), 0.0, 200.0);
            h.settle();
            continue;
        };
        let y = node.center().1;
        if (90.0..=525.0).contains(&y) {
            return;
        }
        let dy = if y > 525.0 { 170.0 } else { -170.0 };
        h.scroll_at((500.0, 300.0), 0.0, dy);
        h.settle();
    }
    panic!("could not bring {role:?} {name:?} into view");
}

#[test]
fn settings_change_skin_appearance_theme_and_language() {
    let mut h = settings_app();
    click_settings_tab(&mut h, "Appearance");
    // Appearance starts simple: style presets and colour mode, with everything else folded.
    assert!(h.find(Role::Label, "Color mode").is_some());
    assert!(h.find(Role::Label, "Style").is_some());
    assert!(
        h.find(Role::RadioButton, "F · Morning Mist Board")
            .is_some()
    );
    assert!(h.find(Role::RadioButton, "E · Sundial Timeline").is_none());
    assert!(h.find(Role::Label, "Theme packs").is_none());
    bring_into_view(&mut h, Role::Button, "Advanced customization");
    h.click(Role::Button, "Advanced customization");
    h.settle();
    // The default colour source shows the accent row under the source selector, not the
    // gallery; the separate Winc light/dark theme grids are gone because presets pick them.
    bring_into_view(&mut h, Role::RadioButton, "Default Winc");
    assert!(h.find(Role::RadioButton, "Default Winc").is_some());
    assert!(h.find(Role::Label, "Light Theme").is_none());
    assert!(h.find(Role::Label, "Dark Theme").is_none());
    assert!(h.find(Role::Label, "Dark Theme").is_none());
    assert!(h.find(Role::RadioButton, "Winc Night Flight").is_none());
    assert!(h.find(Role::Label, "Theme packs").is_none());
    assert!(h.find(Role::RadioButton, "Kyoto Midnight Rain").is_none());

    // Switching the colour source to theme packs shows the gallery.
    bring_into_view(&mut h, Role::RadioButton, "Theme packs");
    h.click(Role::RadioButton, "Theme packs");
    h.settle();
    let pack = tock::theme_pack::find("kyoto-rain", &[]).unwrap();
    let (kit_light, _) = tock::theme::themes_from_pack(pack, tock::settings::UiSkin::Classic);
    assert_eq!(
        h.app.0.store().settings.theme.as_deref(),
        Some("kyoto-rain")
    );
    assert_eq!(h.ctx.theme().background, kit_light.background);
    assert!(h.find(Role::Label, "Light Theme").is_none());
    assert_eq!(
        h.app.0.store().settings.style.preset,
        tock::settings::StylePreset::Custom
    );
    bring_into_view(&mut h, Role::Label, "Theme packs");
    assert!(h.find(Role::Label, "Theme packs").is_some());
    bring_into_view(&mut h, Role::RadioButton, "Sunny Greenhouse");
    h.click(Role::RadioButton, "Sunny Greenhouse");
    h.settle();
    let greenhouse = tock::theme_pack::find("greenhouse", &[]).unwrap();
    let (green_light, _) =
        tock::theme::themes_from_pack(greenhouse, tock::settings::UiSkin::Classic);
    assert_eq!(
        h.app.0.store().settings.theme.as_deref(),
        Some("greenhouse")
    );
    assert_eq!(h.ctx.theme().background, green_light.background);

    // Back to the default Winc source; the preset's Winc palette and accent return.
    bring_into_view(&mut h, Role::RadioButton, "Default Winc");
    h.click(Role::RadioButton, "Default Winc");
    h.settle();
    let paper = h.ctx.theme().background;
    assert_eq!(h.app.0.store().settings.theme, None);
    assert_eq!(paper, tock::theme::theme("winc-paper").background);

    bring_into_view(&mut h, Role::RadioButton, "Dark");
    h.click(Role::RadioButton, "Dark");
    h.settle();
    assert_eq!(h.app.0.store().settings.mode, ThemeMode::Dark);
    assert!(h.ctx.theme().is_dark());

    // The material tiles: primary materials first, legacy ones under More materials.
    bring_into_view(&mut h, Role::Label, "Material");
    assert!(h.find(Role::Label, "Material").is_some());
    for name in [
        "Classic",
        "Paper",
        "Soft edges",
        "Cool glass",
        "Dense",
        "Warm glass",
    ] {
        bring_into_view(&mut h, Role::RadioButton, name);
        assert!(
            h.find(Role::RadioButton, name).is_some(),
            "missing material {name}"
        );
    }
    assert!(h.find(Role::RadioButton, "Cartoon").is_none());
    bring_into_view(&mut h, Role::Button, "More materials");
    h.click(Role::Button, "More materials");
    h.settle();

    let dark_paper = tock::theme::theme("winc-night").background;
    bring_into_view(&mut h, Role::RadioButton, "Cartoon");
    h.click(Role::RadioButton, "Cartoon");
    h.settle();
    assert_eq!(
        h.app.0.store().settings.ui_skin,
        tock::settings::UiSkin::Cartoon
    );
    assert!(h.ctx.theme().radius > 13.0);
    // Materials only change shape: the palette stays exactly the Winc theme's own.
    assert_eq!(h.ctx.theme().background, dark_paper);
    bring_into_view(&mut h, Role::RadioButton, "Retro");
    h.click(Role::RadioButton, "Retro");
    h.settle();
    assert_eq!(
        h.app.0.store().settings.ui_skin,
        tock::settings::UiSkin::Retro
    );
    assert!(h.ctx.theme().radius < 4.0);
    bring_into_view(&mut h, Role::RadioButton, "QQ");
    h.click(Role::RadioButton, "QQ");
    h.settle();
    assert_eq!(h.app.0.store().settings.ui_skin, tock::settings::UiSkin::Qq);
    assert!(h.ctx.theme().radius > 10.0 && h.ctx.theme().radius < 13.0);
    bring_into_view(&mut h, Role::RadioButton, "Classic");
    h.click(Role::RadioButton, "Classic");
    h.settle();
    assert_eq!(
        h.app.0.store().settings.ui_skin,
        tock::settings::UiSkin::Classic
    );
    assert_eq!(h.ctx.theme().radius, 8.0);
    // A new material applies its own shape and marks the style custom.
    bring_into_view(&mut h, Role::RadioButton, "Paper");
    h.click(Role::RadioButton, "Paper");
    h.settle();
    assert_eq!(
        h.app.0.store().settings.ui_skin,
        tock::settings::UiSkin::Paper
    );
    assert!(h.ctx.theme().radius < 6.0 && h.ctx.theme().radius > 4.0);
    assert_eq!(
        h.app.0.store().settings.style.preset,
        tock::settings::StylePreset::Custom
    );
    bring_into_view(&mut h, Role::RadioButton, "Classic");
    h.click(Role::RadioButton, "Classic");
    h.settle();

    // There are no separate Winc light/dark theme grids; switching the mode keeps the
    // preset's Winc pair.
    assert!(h.find(Role::RadioButton, "Winc Night Flight").is_none());
    assert!(h.find(Role::RadioButton, "Winc Daylight").is_none());
    bring_into_view(&mut h, Role::RadioButton, "Light");
    h.click(Role::RadioButton, "Light");
    h.settle();
    assert_eq!(h.app.0.store().settings.mode, ThemeMode::Light);
    assert_eq!(
        h.ctx.theme().background,
        tock::theme::theme("winc-paper").background
    );

    // The accent row sits under the colour source for the default Winc palette.
    bring_into_view(&mut h, Role::RadioButton, "Clay");
    h.click(Role::RadioButton, "Clay");
    h.settle();
    assert_eq!(h.app.0.store().settings.accent_override, Some(Accent::Clay));
    assert_eq!(
        h.ctx.theme().ring,
        cpui::Color::hex(Accent::Clay.rgb(false))
    );
    bring_into_view(&mut h, Role::Button, "Follow theme");
    h.click(Role::Button, "Follow theme");
    h.settle();
    assert_eq!(h.app.0.store().settings.accent_override, None);
    assert_eq!(h.ctx.theme().ring, tock::theme::theme("winc-paper").ring);

    bring_into_view(&mut h, Role::RadioButton, "System");
    h.click(Role::RadioButton, "System");
    h.settle();
    assert_eq!(h.app.0.store().settings.mode, ThemeMode::System);
}

#[test]
fn settings_general_holds_language_and_close_action() {
    let path = temp_file("close-action.json");
    let store = Store::seed(Date::today(), unix_now());
    store.save(&path).unwrap();
    let mut h = settings_with(store, Some(path.clone()));
    assert_eq!(
        h.app.0.store().settings.close_action,
        CloseAction::MinimizeToTray
    );
    // General opens first, with language and window behaviour.
    assert!(h.find(Role::Label, "Language").is_some());
    assert!(h.find(Role::Label, "When closing the window").is_some());
    // Language switches every word right away, this window included.
    h.click(Role::RadioButton, "简体中文");
    h.settle();
    assert_eq!(h.app.0.store().settings.lang, Lang::Zh);
    // The rail entry and the page title both read 通用 now.
    let generals = h
        .all(Role::Label)
        .into_iter()
        .filter(|label| label.name() == Some("通用"))
        .count();
    assert_eq!(generals, 2);
    assert!(h.find(Role::Label, "语言").is_some());
    assert!(h.find(Role::Label, "关闭窗口时").is_some());
    assert!(h.find(Role::RadioButton, "最小化到托盘").is_some());
    // Window close behaviour persists immediately.
    h.click(Role::RadioButton, "直接退出");
    h.settle();
    assert_eq!(h.app.0.store().settings.close_action, CloseAction::Quit);
    let saved = Store::load(&path).unwrap();
    assert_eq!(saved.settings.close_action, CloseAction::Quit);
    h.click(Role::RadioButton, "最小化到托盘");
    h.settle();
    assert_eq!(
        h.app.0.store().settings.close_action,
        CloseAction::MinimizeToTray
    );
    let saved = Store::load(&path).unwrap();
    assert_eq!(saved.settings.close_action, CloseAction::MinimizeToTray);
}

#[test]
fn clearing_completed_asks_first_and_can_be_undone() {
    let mut h = settings_app();
    // Clearing lives on the Data page.
    click_settings_tab(&mut h, "Data");
    h.click(Role::Button, "Clear (3)");
    h.settle();
    assert!(h.find(Role::Button, "Clear").is_some());

    // Cancel leaves everything in place.
    h.click(Role::Button, "Cancel");
    h.settle();
    assert_eq!(h.app.0.store().tasks.iter().filter(|t| t.done).count(), 3);

    h.click(Role::Button, "Clear (3)");
    h.settle();
    h.click(Role::Button, "Clear");
    h.settle();
    assert_eq!(h.app.0.store().tasks.iter().filter(|t| t.done).count(), 0);
    assert!(h.find(Role::Button, "Clear (0)").is_some());

    // The toast shown over the settings window can undo it.
    h.click(Role::Button, "Undo");
    h.settle();
    assert_eq!(h.app.0.store().tasks.iter().filter(|t| t.done).count(), 3);
}

#[test]
fn clearing_completed_from_the_completed_view() {
    let mut h = app();
    h.shortcut(Shortcut::command('4'));
    h.settle();
    h.click(Role::Button, "Clear completed");
    h.settle();
    h.click(Role::Button, "Clear");
    h.settle();
    assert_eq!(h.app.store().tasks.iter().filter(|t| t.done).count(), 0);
    assert!(h.find(Role::Label, "No completed tasks yet").is_some());
    h.click(Role::Button, "Undo");
    h.settle();
    assert_eq!(h.app.store().tasks.iter().filter(|t| t.done).count(), 3);
    assert!(h.find(Role::CheckBox, "回复设计评审邮件").is_some());
}

#[test]
fn empty_views_explain_themselves_and_offer_a_next_step() {
    let mut store = Store::seed(Date::today(), unix_now());
    store.tasks.retain(|task| task.done);
    let mut h = harness_with(store, None);
    h.settle();
    assert!(h.find(Role::Label, "Nothing on your list").is_some());
    let new_task_buttons = h
        .all(Role::Button)
        .into_iter()
        .filter(|button| button.name() == Some("New task"))
        .count();
    assert_eq!(new_task_buttons, 2, "header button and empty-state button");
    h.shortcut(Shortcut::command('n').shift());
    h.settle();
    assert!(h.find(Role::Dialog, "New task").is_some());
    h.key(Key::Escape);
    h.settle();

    h.shortcut(Shortcut::command('2'));
    h.settle();
    assert!(h.find(Role::Label, "Nothing due today").is_some());
    h.click(Role::Button, "View upcoming");
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Upcoming);
    assert!(h.find(Role::Label, "Nothing scheduled ahead").is_some());
}

#[test]
fn every_change_is_saved_to_disk() {
    let path = temp_file("save");
    let mut h = harness_with(Store::seed(Date::today(), unix_now()), Some(path.clone()));

    h.click_at(quick_add_center(&h));
    h.type_text("Persist me");
    h.key(Key::Enter);
    h.frame();
    let saved = Store::load(&path).expect("store on disk");
    assert!(saved.tasks.iter().any(|t| t.title == "Persist me"));

    h.shortcut(Shortcut::command('2'));
    h.settle();
    let saved = Store::load(&path).expect("store on disk");
    assert_eq!(saved.settings.view, View::Today);

    h.click(Role::CheckBox, "梳理本周工作重点");
    h.settle();
    let saved = Store::load(&path).expect("store on disk");
    assert!(
        saved
            .tasks
            .iter()
            .find(|t| t.title == "梳理本周工作重点")
            .unwrap()
            .done
    );

    h.shortcut(Shortcut::command('5'));
    h.settle();
    let saved = Store::load(&path).expect("store on disk");
    assert_eq!(saved.settings.view, View::Projects);

    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn a_remembered_project_view_falls_back_when_the_project_is_gone() {
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.view = View::Project(999);
    let mut h = harness_with(store, None);
    h.settle();
    // The app stays usable: the header falls back to the all-tasks view.
    let titled = h
        .all(Role::Label)
        .into_iter()
        .filter(|label| label.name() == Some("All tasks"))
        .count();
    assert_eq!(titled, 2, "sidebar view and header title");
    assert!(h.find(Role::CheckBox, "给团队发周报").is_some());
}

fn sidebar_label(harness: &Harness<Tock>, name: &str) -> (f32, f32) {
    harness
        .all(Role::Label)
        .into_iter()
        .filter(|label| label.name() == Some(name))
        .min_by(|a, b| a.center().0.total_cmp(&b.center().0))
        .unwrap_or_else(|| panic!("no label {name:?} in the sidebar"))
        .center()
}

#[test]
fn escape_clears_the_quick_add_field_and_the_search() {
    let mut h = app();
    let before = h.app.store().tasks.len();
    h.click_at(quick_add_center(&h));
    h.type_text("Half typed");
    h.frame();
    h.key(Key::Escape);
    h.frame();
    // The text is gone, and Enter right after adds nothing.
    h.key(Key::Enter);
    h.frame();
    assert_eq!(h.app.store().tasks.len(), before);
    assert!(h.find(Role::Label, "Half typed").is_none());

    h.shortcut(Shortcut::command('f'));
    h.settle();
    h.type_text("周报");
    h.settle();
    assert!(h.find(Role::Label, "Search").is_some());
    h.key(Key::Escape);
    h.settle();
    // Back to the normal view, with everything listed again.
    assert!(h.find(Role::CheckBox, "预约年度体检").is_some());
    assert!(h.find(Role::TextInput, "Quick add a task").is_some());
}

#[test]
fn renaming_a_project_from_the_sidebar_menu() {
    let mut h = app();
    // Lists sit low in the sidebar; their labels are the leftmost with those names.
    let at = sidebar_label(&h, "生活");
    h.secondary_click_at(at);
    h.settle();
    h.click(Role::MenuItem, "Rename…");
    h.settle();
    assert!(h.find(Role::Dialog, "Rename project").is_some());

    h.click(Role::TextInput, "Project name");
    h.key(Key::End);
    h.type_text(" & home");
    h.click(Role::Button, "Save");
    h.settle();
    assert!(h.find(Role::Dialog, "Rename project").is_none());
    assert!(
        h.app
            .store()
            .projects
            .iter()
            .any(|list| list.name == "生活 & home")
    );
    // The sidebar row and the task rows' list chips all show the new name.
    assert!(
        h.all(Role::Label)
            .iter()
            .any(|label| label.name() == Some("生活 & home"))
    );

    // Cancelling leaves the name alone.
    let at = sidebar_label(&h, "生活 & home");
    h.secondary_click_at(at);
    h.settle();
    h.click(Role::MenuItem, "Rename…");
    h.settle();
    h.type_text("zzz");
    h.click(Role::Button, "Cancel");
    h.settle();
    assert!(
        h.app
            .store()
            .projects
            .iter()
            .any(|list| list.name == "生活 & home")
    );
}

#[test]
fn deleting_a_project_asks_first_removes_its_tasks_and_can_be_undone() {
    let mut h = app();
    let at = sidebar_label(&h, "工作");
    h.secondary_click_at(at);
    h.settle();
    h.click(Role::MenuItem, "Delete project");
    h.settle();
    assert!(h.find(Role::Dialog, "Delete “工作”?").is_some());

    // Escape backs out without deleting anything.
    h.key(Key::Escape);
    h.settle();
    assert_eq!(h.app.store().projects.len(), 3);
    assert!(h.find(Role::Dialog, "Delete “工作”?").is_none());

    // Asking again works, and confirming removes the list with its tasks.
    h.secondary_click_at(at);
    h.settle();
    h.click(Role::MenuItem, "Delete project");
    h.settle();
    h.click(Role::Button, "Delete");
    h.settle();
    assert_eq!(h.app.store().projects.len(), 2);
    assert!(
        h.app
            .store()
            .projects
            .iter()
            .all(|list| list.name != "工作")
    );
    assert!(
        h.app
            .store()
            .tasks
            .iter()
            .all(|task| task.title != "给团队发周报")
    );
    assert!(h.find(Role::Label, "Deleted project “工作”").is_some());

    h.click(Role::Button, "Undo");
    h.settle();
    assert_eq!(h.app.store().projects.len(), 3);
    assert_eq!(h.app.store().projects[0].name, "工作");
    assert_eq!(task_titled(&h, "给团队发周报").project, 1);
}

#[test]
fn deleting_the_open_project_returns_to_the_overview() {
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.view = View::Project(1);
    let mut h = harness_with(store, None);
    assert_eq!(h.app.store().settings.view, View::Project(1));

    h.secondary_click_at(sidebar_label(&h, "工作"));
    h.settle();
    h.click(Role::MenuItem, "Delete project");
    h.settle();
    h.click(Role::Button, "Delete");
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Projects);
    // The overview lists the two remaining projects and none of the deleted project's tasks.
    for name in ["生活", "学习"] {
        let shown = h
            .all(Role::Label)
            .into_iter()
            .filter(|label| label.name() == Some(name))
            .count();
        assert_eq!(shown, 2, "{name}: sidebar row and project card");
    }
    assert!(h.find(Role::CheckBox, "预约年度体检").is_none());
    let titled = h
        .all(Role::Label)
        .into_iter()
        .filter(|label| label.name() == Some("All projects"))
        .count();
    assert_eq!(titled, 2, "sidebar view and header title");
}

#[test]
fn the_last_project_cannot_be_deleted() {
    let mut store = Store::seed(Date::today(), unix_now());
    store.projects.truncate(1);
    for task in &mut store.tasks {
        task.project = store.projects[0].id;
    }
    let mut h = harness_with(store, None);
    h.secondary_click_at(sidebar_label(&h, "工作"));
    h.settle();
    h.click(Role::MenuItem, "Delete project");
    h.settle();
    assert_eq!(h.app.store().projects.len(), 1);
    assert!(h.find(Role::Label, "Keep at least one project").is_some());
    assert!(h.find(Role::Button, "Delete").is_none());
}

#[test]
fn creating_a_task_from_the_sheet_while_searching_shows_it() {
    let mut h = app();
    let before = h.app.store().tasks.len();
    h.shortcut(Shortcut::command('f'));
    h.settle();
    h.type_text("周报");
    h.settle();
    assert!(h.find(Role::Label, "Search").is_some());

    h.click(Role::Button, "New task");
    h.settle();
    h.click(Role::TextInput, "Title");
    h.type_text("Book the meeting room");
    h.click(Role::Button, "Create task");
    h.settle();

    assert_eq!(h.app.store().tasks.len(), before + 1);
    // The search steps aside so the new task is visible right away.
    assert!(h.find(Role::Label, "Search").is_none());
    assert!(h.find(Role::CheckBox, "Book the meeting room").is_some());
}

#[test]
fn dialogs_keep_the_keyboard_until_they_close() {
    let mut h = app();
    h.click(Role::Button, "New task");
    h.settle();
    // View shortcuts wait while the task sheet is up.
    h.shortcut(Shortcut::command('2'));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::All);
    h.key(Key::Escape);
    h.settle();
    h.shortcut(Shortcut::command('2'));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Today);
}

#[test]
fn the_sheet_edits_notes_and_completion() {
    let mut h = app();
    let label = h.get(Role::Label, "预约年度体检").center();
    h.click_at(label);
    h.settle();
    let notes = h.get(Role::MultilineTextInput, "Notes");
    let before = notes.node.value().unwrap_or_default();
    // Put the caret at the end of the notes and append a line.
    h.click(Role::MultilineTextInput, "Notes");
    h.key(Key::End);
    h.type_text(" Bring the form.");
    h.click(Role::RadioButton, "Done");
    h.settle();
    h.click(Role::Button, "Save");
    h.settle();

    let task = task_titled(&h, "预约年度体检");
    assert!(task.notes.starts_with(before));
    assert!(task.notes.ends_with("Bring the form."));
    assert!(task.done);
    assert_eq!(task.completed_on, Some(Date::today()));
    // Completed, so it left the open list; it shows under Completed.
    assert!(h.find(Role::CheckBox, "预约年度体检").is_none());
    h.shortcut(Shortcut::command('4'));
    h.settle();
    assert!(h.find(Role::CheckBox, "预约年度体检").is_some());
}

fn main_button(harness: &Harness<Tock>, name: &str) -> (f32, f32) {
    harness
        .all(Role::Button)
        .into_iter()
        .filter(|button| button.name() == Some(name))
        .max_by(|a, b| a.center().0.total_cmp(&b.center().0))
        .unwrap_or_else(|| panic!("no button {name:?} in the main area"))
        .center()
}

fn main_label(harness: &Harness<Tock>, name: &str) -> (f32, f32) {
    harness
        .all(Role::Label)
        .into_iter()
        .filter(|label| label.name() == Some(name))
        .max_by(|a, b| a.center().0.total_cmp(&b.center().0))
        .unwrap_or_else(|| panic!("no label {name:?} in the main area"))
        .center()
}

#[test]
fn projects_overview_shows_progress_and_opens_a_project() {
    let mut h = app();
    h.shortcut(Shortcut::command('5'));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Projects);

    let titled = h
        .all(Role::Label)
        .into_iter()
        .filter(|label| label.name() == Some("All projects"))
        .count();
    assert_eq!(titled, 2, "sidebar view and header title");
    assert!(h.find(Role::Label, "3 projects · 6 open tasks").is_some());
    // Each card carries the description, a count of open tasks and of done / total.
    assert!(h.find(Role::Label, "团队协作与季度目标").is_some());
    assert!(h.find(Role::Label, "3 open").is_some());
    assert!(h.find(Role::Label, "1 of 4 done").is_some());
    assert!(h.find(Role::Label, "2 of 4 done").is_some());
    assert!(h.find(Role::Label, "0 of 1 done").is_some());
    // No quick add here; New project takes the header button's place.
    assert!(h.find(Role::TextInput, "Quick add a task").is_none());
    // The header offers New project (the sidebar's "+" carries the same name).
    let new_project_buttons = h
        .all(Role::Button)
        .into_iter()
        .filter(|button| button.name() == Some("New project"))
        .count();
    assert_eq!(new_project_buttons, 2, "sidebar plus and header button");
    assert!(main_button(&h, "New project").0 > 260.0);

    // Clicking a card opens that project's tasks.
    h.click_at(main_label(&h, "生活"));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Project(2));
    assert!(h.find(Role::CheckBox, "预约年度体检").is_some());
    assert!(h.find(Role::CheckBox, "给团队发周报").is_none());
    assert!(
        h.find(Role::Label, "健康、家务与日常安排 · 2 open · 2 completed")
            .is_some()
    );
}

#[test]
fn quick_add_project_picker_targets_another_project() {
    let mut h = app();
    // The picker button is named after the project new tasks go to.
    h.click(Role::Button, "工作");
    h.settle();
    assert!(h.find(Role::MenuItem, "生活").is_some());
    assert!(h.find(Role::MenuItem, "New project…").is_some());
    h.click(Role::MenuItem, "生活");
    h.settle();
    assert!(
        h.find(Role::Button, "生活").is_some(),
        "picker follows the choice"
    );

    h.click_at(quick_add_center(&h));
    h.type_text("Buy milk");
    h.key(Key::Enter);
    h.frame();
    assert_eq!(task_titled(&h, "Buy milk").project, 2);

    // The choice sticks in the Today view too.
    h.shortcut(Shortcut::command('2'));
    h.settle();
    h.click_at(quick_add_center(&h));
    h.type_text("Morning swim");
    h.key(Key::Enter);
    h.frame();
    let task = task_titled(&h, "Morning swim");
    assert_eq!(task.project, 2);
    assert_eq!(task.due, Some(Date::today()));
}

#[test]
fn the_picker_can_create_a_project_for_the_next_task() {
    let mut h = app();
    let before = h.app.store().projects.len();
    h.click(Role::Button, "工作");
    h.settle();
    h.click(Role::MenuItem, "New project…");
    h.settle();
    assert!(h.find(Role::Dialog, "New project").is_some());

    h.click(Role::TextInput, "Project name");
    h.type_text("Errands");
    h.click(Role::TextInput, "Description (optional)");
    h.type_text("Weekend chores around town");
    h.click(Role::Button, "Create");
    h.settle();
    assert!(h.find(Role::Dialog, "New project").is_none());
    assert_eq!(h.app.store().projects.len(), before + 1);
    let project_id = h
        .app
        .store()
        .projects
        .iter()
        .find(|project| project.name == "Errands")
        .map(|project| {
            assert_eq!(project.description, "Weekend chores around town");
            project.id
        })
        .expect("new project");

    // We stay in the all-tasks view and the picker now targets the new project.
    assert_eq!(h.app.store().settings.view, View::All);
    assert!(h.find(Role::Button, "Errands").is_some());
    h.click_at(quick_add_center(&h));
    h.type_text("Pick up parcel");
    h.key(Key::Enter);
    h.frame();
    assert_eq!(task_titled(&h, "Pick up parcel").project, project_id);
}

#[test]
fn the_overview_creates_and_renames_projects_in_place() {
    let mut h = app();
    h.shortcut(Shortcut::command('5'));
    h.settle();
    h.click_at(main_button(&h, "New project"));
    h.settle();
    h.click(Role::TextInput, "Project name");
    h.type_text("Autumn launch");
    h.click(Role::TextInput, "Description (optional)");
    h.type_text("New campaign in stores");
    h.click(Role::Button, "Create");
    h.settle();

    // Still on the overview, with a new card.
    assert_eq!(h.app.store().settings.view, View::Projects);
    assert!(h.find(Role::Label, "4 projects · 6 open tasks").is_some());
    // The new project shows up in the sidebar and as a card.
    let named = h
        .all(Role::Label)
        .into_iter()
        .filter(|label| label.name() == Some("Autumn launch"))
        .count();
    assert_eq!(named, 2, "sidebar row and project card");
    assert!(h.find(Role::Label, "New campaign in stores").is_some());
    assert!(h.find(Role::Label, "0 open").is_some());

    // The card's context menu renames it without leaving the overview.
    let at = main_label(&h, "Autumn launch");
    h.secondary_click_at(at);
    h.settle();
    h.click(Role::MenuItem, "Rename…");
    h.settle();
    assert!(h.find(Role::Dialog, "Rename project").is_some());
    h.click(Role::TextInput, "Project name");
    h.key(Key::End);
    h.type_text(" 2027");
    h.click(Role::Button, "Save");
    h.settle();
    assert!(
        h.app
            .store()
            .projects
            .iter()
            .any(|project| project.name == "Autumn launch 2027")
    );
    assert_eq!(h.app.store().settings.view, View::Projects);
    let renamed = h
        .all(Role::Label)
        .into_iter()
        .filter(|label| label.name() == Some("Autumn launch 2027"))
        .count();
    assert_eq!(renamed, 2, "sidebar row and project card");
}

#[test]
fn the_task_sheet_creates_and_assigns_a_new_project() {
    let mut h = app();
    let before = h.app.store().projects.len();
    h.click(Role::Button, "New task");
    h.settle();
    h.click(Role::TextInput, "Title");
    h.type_text("Order paint");

    // The "+" beside the project selector opens the project dialog over the sheet.
    h.click(Role::Button, "New project");
    h.settle();
    assert!(h.find(Role::Dialog, "New project").is_some());
    h.click(Role::TextInput, "Project name");
    h.type_text("Home Reno");
    h.click(Role::Button, "Create");
    h.settle();
    assert!(h.find(Role::Dialog, "New project").is_none());
    assert_eq!(h.app.store().projects.len(), before + 1);
    let project_id = h
        .app
        .store()
        .projects
        .iter()
        .find(|project| project.name == "Home Reno")
        .map(|project| project.id)
        .expect("new project");

    // Back in the sheet, the draft is intact and the new project is selected.
    assert!(h.find(Role::Dialog, "New task").is_some());
    assert_eq!(
        h.get(Role::TextInput, "Title").node.value(),
        Some("Order paint")
    );
    h.click(Role::Button, "Create task");
    h.settle();
    assert!(h.find(Role::Dialog, "New task").is_none());
    assert_eq!(task_titled(&h, "Order paint").project, project_id);
}

#[test]
fn command_n_from_the_overview_switches_to_all_tasks() {
    let mut h = app();
    h.shortcut(Shortcut::command('5'));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Projects);
    h.shortcut(Shortcut::command('n'));
    h.settle();
    assert_eq!(h.app.store().settings.view, View::All);
    h.type_text("From the overview");
    h.key(Key::Enter);
    h.frame();
    assert!(
        h.app
            .store()
            .tasks
            .iter()
            .any(|task| task.title == "From the overview")
    );
}

#[test]
fn a_task_moved_to_another_project_shows_under_it() {
    let mut h = app();
    let at = main_label(&h, "买咖啡豆和燕麦奶");
    h.secondary_click_at(at);
    h.settle();
    let row = h.get(Role::MenuItem, "Move to project").center();
    h.move_to(row);
    h.frame();
    h.click(Role::MenuItem, "工作");
    h.settle();
    assert_eq!(task_titled(&h, "买咖啡豆和燕麦奶").project, 1);

    // Open the projects overview: 工作 now counts four open tasks.
    h.shortcut(Shortcut::command('5'));
    h.settle();
    assert!(h.find(Role::Label, "4 open").is_some());
}

fn click_settings_tab<A: App>(harness: &mut Harness<A>, label: &str) {
    let at = harness
        .all(Role::Label)
        .into_iter()
        .filter(|item| item.name() == Some(label))
        .min_by(|a, b| a.center().0.total_cmp(&b.center().0))
        .unwrap_or_else(|| panic!("no settings tab {label:?}"))
        .center();
    harness.click_at(at);
    harness.settle();
}

/// A one-shot HTTP server on a free local port for exercising the connectivity test.
fn mock_ai(status: u16, body: &'static str) -> (String, std::thread::JoinHandle<String>) {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buffer = [0u8; 1024];
        let mut content_length = 0usize;
        let mut header_end = None;
        loop {
            let read = stream.read(&mut buffer).unwrap_or(0);
            if read == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..read]);
            if header_end.is_none()
                && let Some(at) = request.windows(4).position(|w| w == b"\r\n\r\n")
            {
                header_end = Some(at + 4);
                let headers = String::from_utf8_lossy(&request[..at]).to_lowercase();
                for line in headers.lines() {
                    if let Some(value) = line.strip_prefix("content-length:") {
                        content_length = value.trim().parse().unwrap_or(0);
                    }
                }
            }
            if let Some(end) = header_end
                && request.len() >= end + content_length
            {
                break;
            }
        }
        let response = format!(
            "HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
        String::from_utf8_lossy(&request).into_owned()
    });
    (format!("http://127.0.0.1:{port}/v1"), handle)
}

#[test]
fn the_main_window_opens_settings_without_changing_its_own_view() {
    let mut h = app();
    // The gear button (and ⌘,) asks for the child window; the main window keeps its list.
    h.click(Role::Button, "Settings");
    h.settle();
    assert!(h.find(Role::CheckBox, "给团队发周报").is_some());
    assert!(h.find(Role::Button, "Settings").is_some());
    h.shortcut(Shortcut::command(','));
    h.settle();
    assert!(h.find(Role::CheckBox, "给团队发周报").is_some());
}

#[test]
fn pet_can_use_a_bundled_sprite_sheet() {
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.pet.enabled = true;
    store.settings.pet.sprite = Some("puppy".into());
    store.pet_reminded_on = Some(Date::today().to_string());
    let mut h = pet_harness(store);
    assert!(h.find(Role::Button, "Puppy").is_some());
    h.click(Role::Button, "Puppy");
    h.settle();
    assert!(h.find(Role::TextInput, "New task from the pet").is_some());
}

#[test]
fn settings_pet_picks_another_curated_pet() {
    let path = temp_file("curated-pet.json");
    let store = Store::seed(Date::today(), unix_now());
    store.save(&path).unwrap();
    let mut h = settings_with(store, Some(path.clone()));
    click_settings_tab(&mut h, "Pet");
    assert!(h.find(Role::RadioButton, "Clay Fox").is_some());
    assert!(h.find(Role::RadioButton, "Puppy").is_some());
    assert!(h.find(Role::Button, "Upload pet ZIP").is_some());

    h.click(Role::RadioButton, "Puppy");
    h.settle();
    assert_eq!(
        h.app.0.store().settings.pet.sprite.as_deref(),
        Some("puppy")
    );
    let saved = Store::load(&path).unwrap();
    assert_eq!(saved.settings.pet.sprite.as_deref(), Some("puppy"));

    h.click(Role::RadioButton, "Lipi");
    h.settle();
    assert_eq!(
        h.app.0.store().settings.pet.sprite.as_deref(),
        Some("siamese")
    );
    assert_eq!(
        Store::load(&path).unwrap().settings.pet.sprite.as_deref(),
        Some("siamese")
    );
}

#[test]
fn pet_click_opens_input_picks_project_and_adds_on_enter() {
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.pet.enabled = true;
    store.pet_reminded_on = Some(Date::today().to_string());
    let mut h = pet_harness(store);
    assert!(h.find(Role::Button, "Clay Fox").is_some());
    assert!(h.find(Role::TextInput, "New task from the pet").is_none());

    // Clicking the pet opens the floating input card.
    h.click(Role::Button, "Clay Fox");
    h.settle();
    assert!(h.find(Role::TextInput, "New task from the pet").is_some());
    assert!(h.find(Role::Button, "工作").is_some());

    // The picker opens an inline grid of project chips; pick 学习 from it.
    h.click(Role::Button, "工作");
    h.settle();
    assert!(h.find(Role::Button, "学习").is_some());
    h.click(Role::Button, "学习");
    h.settle();

    h.click(Role::TextInput, "New task from the pet");
    h.type_text("买猫粮");
    h.key(Key::Enter);
    h.settle();

    let store = h.app.0.store();
    let task = store
        .tasks
        .iter()
        .find(|task| task.title == "买猫粮")
        .expect("task added from the pet");
    assert_eq!(
        task.project, 3,
        "added to the project picked in the pet card"
    );
    assert_eq!(task.due, None);
    assert_eq!(task.priority, Priority::None);
    // The card closes after adding.
    assert!(h.find(Role::TextInput, "New task from the pet").is_none());
}

#[test]
fn pet_empty_input_does_not_add_a_task() {
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.pet.enabled = true;
    store.pet_reminded_on = Some(Date::today().to_string());
    let mut h = pet_harness(store);
    let before = h.app.0.store().tasks.len();
    h.click(Role::Button, "Clay Fox");
    h.settle();
    h.click(Role::TextInput, "New task from the pet");
    h.type_text("   ");
    h.key(Key::Enter);
    h.settle();
    assert_eq!(h.app.0.store().tasks.len(), before);
}

#[test]
fn pet_reminds_today_tasks_once_each_morning() {
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.pet.enabled = true;
    store.pet_reminded_on = None;
    store.settings.lang = Lang::En;
    let mut app = Tock::new(store, None);
    // Before 09:00 there is no reminder yet; set the clock before the first frame.
    app.set_pet_clock(&Date::today().to_string(), 8 * 60 + 30);
    let mut h = Harness::with(
        Setup::new()
            .size(396, 300)
            .theme(tock::theme::theme("winc-paper")),
        PetProbe(app),
    );
    h.ctx.set_keymap(keymap());
    h.ctx.set_locale(cpui::Locale::en());
    h.frame();
    assert!(h.find(Role::Label, "Good morning!").is_none());
    assert_eq!(h.app.0.store().pet_reminded_on, None);

    // At 09:00 the pet greets with today's (and overdue) tasks.
    h.app.0.set_pet_clock(&Date::today().to_string(), 9 * 60);
    h.frame();
    assert_eq!(
        h.app.0.store().pet_reminded_on.as_deref(),
        Some(Date::today().to_string().as_str())
    );
    assert!(
        h.find(Role::Label, "Good morning! 3 tasks due today")
            .is_some()
    );
    assert!(h.find(Role::Label, "给团队发周报 · overdue").is_some());
    assert!(h.find(Role::Label, "预约年度体检").is_some());

    // Dismissing does not bring it back the same day.
    h.click(Role::Button, "Close");
    h.settle();
    assert!(
        h.find(Role::Label, "Good morning! 3 tasks due today")
            .is_none()
    );
    h.frame();
    assert!(
        h.find(Role::Label, "Good morning! 3 tasks due today")
            .is_none()
    );
}

#[test]
fn settings_pet_toggles_the_pet_and_picks_a_pet() {
    let path = temp_file("pet.json");
    let store = Store::seed(Date::today(), unix_now());
    store.save(&path).unwrap();
    let mut h = settings_with(store, Some(path.clone()));
    click_settings_tab(&mut h, "Pet");
    assert!(h.find(Role::Label, "Enable desktop pet").is_some());
    assert!(h.find(Role::RadioButton, "Clay Fox").is_some());

    h.click(Role::RadioButton, "Puppy");
    h.settle();
    assert_eq!(
        h.app.0.store().settings.pet.sprite.as_deref(),
        Some("puppy")
    );
    assert_eq!(
        Store::load(&path).unwrap().settings.pet.sprite.as_deref(),
        Some("puppy")
    );

    h.click(Role::Switch, "Enable desktop pet");
    h.settle();
    assert!(h.app.0.store().settings.pet.enabled);
    assert!(Store::load(&path).unwrap().settings.pet.enabled);

    h.click(Role::Switch, "Enable desktop pet");
    h.settle();
    assert!(!h.app.0.store().settings.pet.enabled);
    assert!(!Store::load(&path).unwrap().settings.pet.enabled);
}

#[test]
fn settings_rail_switches_between_pages() {
    let mut h = settings_app();
    // General opens first: language and window behaviour live here.
    assert!(h.find(Role::Label, "Language").is_some());
    assert!(h.find(Role::Label, "When closing the window").is_some());

    // Theme Studio is gone from the rail.
    assert!(h.find(Role::Label, "Theme Studio").is_none());
    assert!(h.find(Role::Label, "主题工坊").is_none());

    click_settings_tab(&mut h, "Appearance");
    assert!(h.find(Role::Label, "Color mode").is_some());
    assert!(h.find(Role::Label, "Style").is_some());
    assert!(h.find(Role::Label, "Themes").is_none());

    click_settings_tab(&mut h, "Pet");
    assert!(h.find(Role::Label, "Enable desktop pet").is_some());
    assert!(h.find(Role::RadioButton, "Clay Fox").is_some());

    click_settings_tab(&mut h, "AI");
    assert!(h.find(Role::Label, "Provider").is_some());
    assert!(h.find(Role::Button, "Test").is_some());

    click_settings_tab(&mut h, "Data");
    assert!(h.find(Role::Button, "Clear (3)").is_some());

    click_settings_tab(&mut h, "Shortcuts");
    assert!(h.find(Role::Label, "Quick add a task").is_some());
    assert!(h.find(Role::Label, "Clear the quick-add field").is_some());

    click_settings_tab(&mut h, "About");
    let version = format!("Version {}", env!("CARGO_PKG_VERSION"));
    assert!(h.find(Role::Label, &version).is_some());
    assert!(h.find(Role::Label, "CPUI 0.4.3 · Immediate Mode").is_some());
}

/// Opens the inline editor of an AI row, replaces its text and commits with Enter.
fn edit_inline<A: App>(
    h: &mut Harness<A>,
    input_role: Role,
    shown: &str,
    input_label: &str,
    text: &str,
) {
    h.click(Role::Button, shown);
    h.settle();
    h.click(input_role, input_label);
    h.shortcut(Shortcut::command('a'));
    h.type_text(text);
    h.key(Key::Enter);
    h.settle();
}

/// Opens the inline editor of an AI row and clears it.
fn clear_inline<A: App>(h: &mut Harness<A>, input_role: Role, shown: &str, input_label: &str) {
    h.click(Role::Button, shown);
    h.settle();
    h.click(input_role, input_label);
    h.shortcut(Shortcut::command('a'));
    h.key(Key::Backspace);
    h.key(Key::Enter);
    h.settle();
}

#[test]
fn ai_provider_presets_fill_in_address_and_model() {
    let mut h = settings_app();
    click_settings_tab(&mut h, "AI");

    // The telecom gateway is ready out of the box, needing only a key.
    assert!(h.find(Role::Button, "China Telecom AI Gateway").is_some());
    assert!(
        h.find(Role::Button, "https://aigw.telecomjs.com/v1")
            .is_some()
    );
    assert!(h.find(Role::Button, "deepseek-v4.1-flash-new").is_some());
    assert!(h.find(Role::Label, "Image model").is_none());
    assert!(h.find(Role::Button, "Not set").is_some());
    assert!(h.find(Role::Button, "Test").is_some());

    // Picking another preset fills its address and usual model.
    h.click(Role::Button, "China Telecom AI Gateway");
    h.settle();
    h.click(Role::MenuItem, "Ollama (local)");
    h.settle();
    assert_eq!(h.app.0.store().settings.ai.provider, AiProvider::Ollama);
    assert!(h.find(Role::Button, "http://localhost:11434/v1").is_some());
    assert!(h.find(Role::Button, "qwen2.5:7b").is_some());

    // A typed address survives switching to Custom.
    edit_inline(
        &mut h,
        Role::TextInput,
        "http://localhost:11434/v1",
        "Service URL",
        "https://models.example.test/v1",
    );
    h.click(Role::Button, "Ollama (local)");
    h.settle();
    h.click(Role::MenuItem, "Custom (OpenAI-compatible)");
    h.settle();
    assert_eq!(h.app.0.store().settings.ai.provider, AiProvider::Custom);
    assert!(
        h.find(Role::Button, "https://models.example.test/v1")
            .is_some()
    );
}

#[test]
fn ai_settings_are_saved_and_reloaded() {
    let path = temp_file("ai-save");
    let mut h = settings_with(Store::seed(Date::today(), unix_now()), Some(path.clone()));
    click_settings_tab(&mut h, "AI");

    edit_inline(
        &mut h,
        Role::TextInput,
        "https://aigw.telecomjs.com/v1",
        "Service URL",
        "https://ai.example.test/v1",
    );
    edit_inline(
        &mut h,
        Role::TextInput,
        "deepseek-v4.1-flash-new",
        "Model",
        "my-model",
    );
    edit_inline(
        &mut h,
        Role::PasswordInput,
        "Not set",
        "API Key",
        "sk-secret-123",
    );

    // The key is masked on screen (ten dots and its last four characters)...
    assert!(
        h.find(Role::Button, "••••••••-123").is_some(),
        "expected the masked key"
    );
    assert!(h.find(Role::Button, "sk-secret-123").is_none());
    // ...and written to disk with the rest of the configuration.
    let saved = Store::load(&path).expect("store on disk");
    assert_eq!(saved.settings.ai.api_url, "https://ai.example.test/v1");
    assert_eq!(saved.settings.ai.model, "my-model");
    assert_eq!(saved.settings.ai.api_key, "sk-secret-123");

    // A fresh settings window started from that file shows the same configuration.
    let mut reopened = settings_with(saved, None);
    click_settings_tab(&mut reopened, "AI");
    assert!(
        reopened
            .find(Role::Button, "https://ai.example.test/v1")
            .is_some()
    );
    assert!(reopened.find(Role::Button, "my-model").is_some());
    assert!(reopened.find(Role::Button, "••••••••-123").is_some());

    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn ai_fields_edit_inline_and_escape_cancels() {
    let mut h = settings_app();
    click_settings_tab(&mut h, "AI");
    let default_url = "https://aigw.telecomjs.com/v1";

    // Escape puts the value from before editing back.
    h.click(Role::Button, default_url);
    h.settle();
    h.click(Role::TextInput, "Service URL");
    h.type_text(" and more");
    h.key(Key::Escape);
    h.settle();
    assert_eq!(h.app.0.store().settings.ai.api_url, default_url);
    assert!(h.find(Role::Button, default_url).is_some());

    // Only changed fields carry Winc's "Reset" link: typing an address shows just one.
    edit_inline(
        &mut h,
        Role::TextInput,
        default_url,
        "Service URL",
        "https://typed.example.test/v1",
    );
    let restores: Vec<_> = h
        .all(Role::Button)
        .into_iter()
        .filter(|button| button.name() == Some("Reset"))
        .collect();
    assert_eq!(restores.len(), 1, "the changed address only");
    h.click_at(restores[0].center());
    h.settle();
    assert_eq!(h.app.0.store().settings.ai.api_url, default_url);

    edit_inline(
        &mut h,
        Role::PasswordInput,
        "Not set",
        "API Key",
        "sk-temp-9999",
    );
    assert_eq!(h.app.0.store().settings.ai.api_key, "sk-temp-9999");
    let restores: Vec<_> = h
        .all(Role::Button)
        .into_iter()
        .filter(|button| button.name() == Some("Reset"))
        .collect();
    assert_eq!(restores.len(), 1, "the changed key only");
    h.click_at(restores[0].center());
    h.settle();
    assert_eq!(h.app.0.store().settings.ai.api_key, "");
    assert!(h.find(Role::Button, "Not set").is_some());
}

#[test]
fn ai_test_explains_missing_fields() {
    let mut h = settings_app();
    click_settings_tab(&mut h, "AI");

    clear_inline(
        &mut h,
        Role::TextInput,
        "https://aigw.telecomjs.com/v1",
        "Service URL",
    );
    // Both the empty address and the unset key read Not set; the address is the upper row.
    let not_set: Vec<_> = h
        .all(Role::Button)
        .into_iter()
        .filter(|button| button.name() == Some("Not set"))
        .collect();
    assert_eq!(not_set.len(), 2);
    let address = not_set
        .iter()
        .min_by(|a, b| a.center().1.total_cmp(&b.center().1))
        .expect("address value")
        .center();
    h.click(Role::Button, "Test");
    h.frame();
    assert!(
        h.find(
            Role::Label,
            "Connection failed: Enter the service URL first."
        )
        .is_some()
    );

    // A URL without a model fails the same way, before any request is sent.
    h.click_at(address);
    h.settle();
    h.click(Role::TextInput, "Service URL");
    h.shortcut(Shortcut::command('a'));
    h.type_text("http://127.0.0.1:9/v1");
    h.key(Key::Enter);
    h.settle();
    clear_inline(&mut h, Role::TextInput, "deepseek-v4.1-flash-new", "Model");
    h.click(Role::Button, "Test");
    h.frame();
    assert!(
        h.find(Role::Label, "Connection failed: Enter a model name first.")
            .is_some()
    );
}

#[test]
fn ai_connection_test_against_a_local_service() {
    let body =
        r#"{"id":"mock","choices":[{"index":0,"message":{"role":"assistant","content":"pong"}}]}"#;
    let (url, server) = mock_ai(200, body);
    let mut h = settings_app();
    click_settings_tab(&mut h, "AI");

    edit_inline(
        &mut h,
        Role::TextInput,
        "https://aigw.telecomjs.com/v1",
        "Service URL",
        &url,
    );
    edit_inline(
        &mut h,
        Role::PasswordInput,
        "Not set",
        "API Key",
        "sk-local-test",
    );
    edit_inline(
        &mut h,
        Role::TextInput,
        "deepseek-v4.1-flash-new",
        "Model",
        "mock-model",
    );
    assert_eq!(h.app.0.store().settings.ai.api_url, url);
    assert_eq!(h.app.0.store().settings.ai.api_key, "sk-local-test");
    assert_eq!(h.app.0.store().settings.ai.model, "mock-model");

    // The request runs on a background thread and wakes the interface when it is done.
    h.click(Role::Button, "Test");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut outcome = None;
    while std::time::Instant::now() < deadline {
        h.frame();
        outcome = h
            .all(Role::Label)
            .into_iter()
            .filter_map(|label| label.name().map(str::to_string))
            .find(|name| {
                name.starts_with("Connected · ") || name.starts_with("Connection failed: ")
            });
        if outcome.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        outcome
            .as_deref()
            .is_some_and(|line| line.starts_with("Connected · HTTP 200")),
        "expected a success line, got {outcome:?}"
    );

    let request = server.join().unwrap();
    assert!(
        request.starts_with("POST /v1/chat/completions "),
        "unexpected request line: {request}"
    );
    assert!(
        request
            .to_lowercase()
            .contains("authorization: bearer sk-local-test")
    );
    assert!(request.contains(r#""model":"mock-model""#));
}

#[test]
fn ai_connection_test_shows_the_service_error() {
    let body = r#"{"error":{"message":"Invalid API key","type":"authentication_error"}}"#;
    let (url, server) = mock_ai(401, body);
    let mut h = settings_app();
    click_settings_tab(&mut h, "AI");

    edit_inline(
        &mut h,
        Role::TextInput,
        "https://aigw.telecomjs.com/v1",
        "Service URL",
        &url,
    );
    h.click(Role::Button, "Test");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut outcome = None;
    while std::time::Instant::now() < deadline {
        h.frame();
        outcome = h
            .all(Role::Label)
            .into_iter()
            .filter_map(|label| label.name().map(str::to_string))
            .find(|name| name.starts_with("Connection failed: "));
        if outcome.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let _ = server.join().unwrap();
    assert_eq!(
        outcome.as_deref(),
        Some("Connection failed: HTTP 401 · Invalid API key")
    );
}

#[test]
fn settings_search_finds_settings_and_jumps_to_their_page() {
    let mut h = settings_app();
    h.click(Role::TextInput, "Search Settings");
    h.type_text("API Key");
    h.settle();
    let hit = h
        .all(Role::Label)
        .into_iter()
        .find(|label| label.name() == Some("API Key"))
        .expect("a result row for API key");
    h.click_at(hit.center());
    h.settle();
    // The result opened its page and cleared the search.
    assert!(h.find(Role::Button, "Test").is_some());
    assert!(
        h.get(Role::TextInput, "Search Settings")
            .node
            .value()
            .is_none_or(|value| value.is_empty())
    );

    h.click(Role::TextInput, "Search Settings");
    h.type_text("nothing like that");
    h.settle();
    assert!(h.find(Role::Label, "No matching settings").is_some());
}

#[test]
fn plugin_template_downloads_and_uses_host_actions() {
    let path = temp_file("plugin-template");
    let plugins_dir = path.parent().unwrap().join("plugins");
    let mut h = harness_with(Store::seed(Date::today(), unix_now()), Some(path.clone()));
    h.click(Role::Label, "Plugin Market");
    h.settle();
    h.click(Role::Button, "Template");
    h.settle();

    // The template folder is written into the plugin directory and rescanned right away.
    let template = plugins_dir.join("plugin-template");
    assert!(template.join("plugin.json").is_file());
    assert!(template.join("main.py").is_file());
    assert!(
        h.all(Role::Label)
            .iter()
            .any(|label| label.name() == Some("Plugin Template"))
    );

    h.click(Role::Label, "Plugin Template");
    h.settle();
    h.click(Role::Button, "Install");
    h.settle();
    // Ask the template to show a dialog as well as the toast/storage actions.
    h.click(Role::RadioButton, "Yes");
    h.settle();
    h.click(Role::Button, "Run now");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut saw_dialog = false;
    while std::time::Instant::now() < deadline {
        h.frame();
        if h.find(Role::Button, "知道了").is_some() {
            saw_dialog = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(saw_dialog, "the template dialog action should open a modal");
    assert!(h.all(Role::Label).iter().any(|label| {
        label
            .name()
            .is_some_and(|name| name.starts_with("My Daily Report："))
    }));
    let config = h.app.store().plugins.get("plugin-template").unwrap();
    assert!(config.last_ok, "{}", config.last_status);
    assert_eq!(config.storage.get("runs").map(String::as_str), Some("1"));
    assert!(!config.last_report.is_empty());
    // Dismiss the modal dialog requested by the plugin.
    h.click(Role::Button, "知道了");
    h.settle();
    assert!(h.find(Role::Button, "知道了").is_none());

    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn hovering_a_week_chart_bar_shows_its_count_without_a_date() {
    let mut h = app();
    let today = Date::today();
    let (days, _) = h.app.store().week(today);
    let count = days[6];
    // The bar is exposed with its count; hovering it paints the number above the bar.
    let bar = count.to_string();
    h.hover(Role::Group, &bar);
    h.settle();
    // No weekday/date readout is added; the header still shows only the weekly total.
    let weekdays = tock::i18n::week_labels(Lang::En, today);
    let unexpected = format!("{} · {count} done", weekdays[6]);
    assert!(h.find(Role::Label, &unexpected).is_none());
    assert!(h.find(Role::Label, "Done in 7 days").is_some());
}

#[test]
fn daily_task_summary_plugin_uses_ai_to_write_a_rich_summary() {
    let content = "今天工作推进顺利，团队周报已按时发送，整体节奏稳健。";
    let body = r#"{"id":"mock","choices":[{"index":0,"message":{"role":"assistant","content":"今天工作推进顺利，团队周报已按时发送，整体节奏稳健。"}}]}"#;
    let (ai_url, ai_server) = mock_ai(200, body);
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.ai.api_url = ai_url;
    store.settings.ai.model = "mock-model".into();
    store.settings.ai.api_key = "sk-local-test".into();
    let mut h = harness_with(store, None);
    h.click(Role::Label, "Plugin Market");
    h.settle();
    assert!(
        h.all(Role::Label)
            .iter()
            .any(|label| label.name() == Some("Daily Task Summary"))
    );
    h.click(Role::Label, "Daily Task Summary");
    h.settle();
    h.click(Role::Button, "Install");
    h.settle();
    h.click(Role::Button, "Run now");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut saw_dialog = false;
    while std::time::Instant::now() < deadline {
        h.frame();
        if h.find(Role::Button, "OK").is_some() {
            saw_dialog = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(saw_dialog, "the summary dialog should open");
    let config = h.app.store().plugins.get("daily-task-summary").unwrap();
    assert!(config.last_ok, "{}", config.last_status);
    // The report is the AI's prose, not the deterministic count template.
    assert_eq!(config.last_report, content);
    assert!(h.find(Role::Label, content).is_some());

    let request = ai_server.join().unwrap();
    assert!(request.starts_with("POST /v1/chat/completions "));
    assert!(request.contains(r#""model":"mock-model""#));
    assert!(
        request.to_lowercase().contains("daily task summary"),
        "{request}"
    );
    assert!(request.contains("给团队发周报"), "{request}");

    h.click(Role::Button, "OK");
    h.settle();
    assert!(h.find(Role::Button, "OK").is_none());
}

/// Builds a main-window harness whose CPUI themes/appearance match the store's style.
fn styled_app(mut store: Store, dark: bool) -> Harness<Tock> {
    store.settings.lang = Lang::En;
    store.settings.mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let themes = tock::app::store_themes(&store, &[]);
    let mut h = harness_with(store, None);
    h.ctx.set_appearance(if dark {
        cpui::Appearance::Dark
    } else {
        cpui::Appearance::Light
    });
    h.ctx.set_themes(themes.0, themes.1);
    h.settle();
    h
}

fn preseeded_preset(preset: tock::settings::StylePreset) -> Store {
    let mut store = Store::seed(Date::today(), unix_now());
    tock::style::apply_preset(&mut store.settings, preset);
    store
}

#[test]
fn style_presets_and_manual_controls_choose_the_look() {
    use tock::settings::{Backdrop, Layout, Page, StylePreset, UiSkin};
    let mut h = settings_app();
    click_settings_tab(&mut h, "Appearance");
    // The page stays simple: style presets and colour mode first; the rest is folded away.
    assert!(h.find(Role::Label, "Style").is_some());
    assert!(h.find(Role::Label, "Color mode").is_some());
    // Page switching lives on the pages themselves; appearance carries no page/layout group.
    assert!(h.find(Role::Label, "Page").is_none());
    assert!(h.find(Role::Label, "List layout").is_none());
    assert!(h.find(Role::Label, "Material").is_none());
    assert!(
        h.find(Role::RadioButton, "F · Morning Mist Board")
            .is_some()
    );
    assert!(h.find(Role::RadioButton, "E · Sundial Timeline").is_none());
    // No blank "Custom" preset card.
    assert!(h.find(Role::RadioButton, "Custom").is_none());
    let view_before = h.app.0.store().settings.view;

    // One-click Bento preset: list layout, material, backdrop and recommended pack.
    h.click(Role::RadioButton, "B · Floating Greenhouse");
    h.settle();
    let style = h.app.0.store().settings.style.clone();
    assert_eq!(style.preset, StylePreset::Bento);
    assert_eq!(style.base, StylePreset::Bento);
    assert_eq!(style.skin, UiSkin::Glass);
    assert_eq!(style.page, Page::List);
    assert_eq!(style.layout, Layout::Bento);
    assert_eq!(style.backdrop, Backdrop::SoftLight);
    assert_eq!(h.app.0.store().settings.ui_skin, UiSkin::Glass);
    assert_eq!(
        h.app.0.store().settings.theme.as_deref(),
        Some("greenhouse")
    );
    assert!(h.ctx.theme().radius >= 19.0);
    assert_eq!(h.app.0.store().settings.view, view_before);

    // Advanced customization reveals the individual controls.
    bring_into_view(&mut h, Role::Button, "Advanced customization");
    h.click(Role::Button, "Advanced customization");
    h.settle();
    for group in [
        "Islands",
        "Panels",
        "Backdrop",
        "Material",
        "Colours",
        "Theme packs",
    ] {
        bring_into_view(&mut h, Role::Label, group);
        assert!(
            h.find(Role::Label, group).is_some(),
            "missing group {group}"
        );
    }
    // The Bento preset uses a theme pack, so the pack gallery is shown instead of Winc grids.
    bring_into_view(&mut h, Role::Label, "Theme packs");
    assert!(h.find(Role::RadioButton, "Sunny Greenhouse").is_some());
    assert!(h.find(Role::RadioButton, "Default Winc").is_some());
    assert!(h.find(Role::Label, "Light Theme").is_none());

    // Manual tweaks keep the palette and mark the style custom, remembering its base.
    bring_into_view(&mut h, Role::RadioButton, "Paper");
    h.click(Role::RadioButton, "Paper");
    h.settle();
    let settings = h.app.0.store().settings.clone();
    assert_eq!(settings.style.skin, UiSkin::Paper);
    assert_eq!(settings.style.layout, Layout::Bento);
    assert_eq!(settings.style.preset, StylePreset::Custom);
    assert_eq!(settings.style.base, StylePreset::Bento);
    assert_eq!(settings.theme.as_deref(), Some("greenhouse"));
    bring_into_view(&mut h, Role::Button, "Reset to preset");
    assert!(
        h.find(Role::Label, "Customized from “B · Floating Greenhouse”")
            .is_some()
    );
    assert!(h.find(Role::Button, "Reset to preset").is_some());

    // Resetting returns to the preset the tweaks started from.
    bring_into_view(&mut h, Role::Button, "Reset to preset");
    h.click(Role::Button, "Reset to preset");
    h.settle();
    let settings = h.app.0.store().settings.clone();
    assert_eq!(settings.style.preset, StylePreset::Bento);
    assert_eq!(settings.style.base, StylePreset::Bento);
    assert_eq!(settings.style.skin, UiSkin::Glass);
    assert_eq!(settings.style.page, Page::List);
    assert_eq!(settings.style.layout, Layout::Bento);
    assert_eq!(settings.theme.as_deref(), Some("greenhouse"));
    assert!(
        h.find(Role::Label, "Customized from “B · Floating Greenhouse”")
            .is_none()
    );
    assert!(h.find(Role::Button, "Reset to preset").is_none());

    // Another preset applies its own palette, material and backdrop; the page is untouched.
    bring_into_view(&mut h, Role::RadioButton, "D · Rain Lanterns");
    h.click(Role::RadioButton, "D · Rain Lanterns");
    h.settle();
    let settings = h.app.0.store().settings.clone();
    assert_eq!(settings.style.preset, StylePreset::RainLantern);
    assert_eq!(settings.style.skin, UiSkin::Nocturne);
    assert_eq!(settings.style.page, Page::List);
    assert_eq!(settings.style.layout, Layout::Bento);
    assert_eq!(settings.style.backdrop, Backdrop::Theme);
    assert_eq!(settings.theme.as_deref(), Some("kyoto-rain"));
    assert_eq!(settings.accent_override, None);

    // The island geometry controls belong to the floating-island layout.
    bring_into_view(&mut h, Role::Label, "Corner radius");
    assert!(h.find(Role::Label, "Inner padding").is_some());

    // Both panel controls stay available now that pages switch in place.
    bring_into_view(&mut h, Role::Switch, "Right panel");
    assert!(h.find(Role::Switch, "Right panel").is_some());
    h.click(Role::Switch, "Right panel");
    h.settle();
    assert!(!h.app.0.store().settings.style.detail_pane);
    // Backdrop choices no longer include a separate rain-lantern scene; strength shows
    // only when the chosen backdrop can paint something.
    bring_into_view(&mut h, Role::RadioButton, "None");
    h.click(Role::RadioButton, "None");
    h.settle();
    assert_eq!(h.app.0.store().settings.style.backdrop, Backdrop::None);
    assert!(h.find(Role::Label, "Backdrop strength").is_none());
    bring_into_view(&mut h, Role::RadioButton, "Soft glow");
    h.click(Role::RadioButton, "Soft glow");
    h.settle();
    assert_eq!(h.app.0.store().settings.style.backdrop, Backdrop::SoftLight);
    assert!(h.find(Role::Label, "Backdrop strength").is_some());
    assert!(h.find(Role::RadioButton, "Rain lanterns").is_none());

    // A new curated preset resets everything to its own bundle and leaves the view and
    // the current page alone.
    bring_into_view(&mut h, Role::RadioButton, "F · Morning Mist Board");
    h.click(Role::RadioButton, "F · Morning Mist Board");
    h.settle();
    let settings = h.app.0.store().settings.clone();
    assert_eq!(settings.style.preset, StylePreset::Board);
    assert_eq!(settings.style.base, StylePreset::Board);
    assert_eq!(settings.style.skin, UiSkin::Soft);
    assert_eq!(settings.style.page, Page::List);
    assert_eq!(settings.style.layout, Layout::List);
    assert_eq!(settings.view, view_before);
    assert_eq!(settings.theme_light, "mist");
    assert_eq!(settings.theme_dark, "dusk");
    // The list layout is no longer islands, so the island geometry group folds away.
    assert!(h.find(Role::Label, "Corner radius").is_none());
}

#[test]
fn rows_open_the_task_sheet_in_list_and_bento_layouts() {
    // The classic list: a row click opens the task sheet; there is no details panel.
    let store = preseeded_preset(tock::settings::StylePreset::Paper);
    let mut h = styled_app(store, false);
    let at = h.get(Role::Label, "预约年度体检").center();
    h.click_at(at);
    h.settle();
    assert!(h.find(Role::Dialog, "Task details").is_some());
    assert_eq!(
        h.get(Role::TextInput, "Title").node.value(),
        Some("预约年度体检")
    );
    h.click(Role::RadioButton, "High");
    h.click(Role::Button, "Save");
    h.settle();
    assert!(h.find(Role::Dialog, "Task details").is_none());
    assert_eq!(task_titled(&h, "预约年度体检").priority, Priority::High);

    // Floating islands keep only the sidebar and the list; the same sheet opens.
    let mut store = preseeded_preset(tock::settings::StylePreset::Bento);
    // The floating soft-light backdrop animates forever; keep this layout test fast.
    store.settings.style.backdrop = tock::settings::Backdrop::None;
    let mut h = styled_app(store, false);
    assert!(h.find(Role::Label, "Task details").is_none());
    let at = h.get(Role::Label, "预约年度体检").center();
    h.click_at(at);
    h.settle();
    assert!(h.find(Role::Dialog, "Task details").is_some());
    assert_eq!(
        h.get(Role::TextInput, "Title").node.value(),
        Some("预约年度体检")
    );
    h.click(Role::Button, "Cancel");
    h.settle();
    assert!(h.find(Role::Dialog, "Task details").is_none());
}

/// Clicks the control in `role` named `control` belonging to the card titled `near`.
fn click_near<A: App>(h: &mut Harness<A>, near: &str, role: Role, control: &str) {
    let target = h.get(Role::Label, near).center();
    let all: Vec<(f32, f32)> = h
        .all(role)
        .into_iter()
        .filter(|item| item.name() == Some(control))
        .map(|item| item.center())
        .collect();
    // Prefer a control below the title inside the same card.
    let below: Vec<(f32, f32)> = all
        .iter()
        .copied()
        .filter(|p| p.1 > target.1 && p.1 - target.1 < 170.0 && (p.0 - target.0).abs() < 260.0)
        .collect();
    let at = if let Some(best) = below
        .into_iter()
        .min_by(|a, b| (a.1 - target.1).total_cmp(&(b.1 - target.1)))
    {
        best
    } else {
        all.into_iter()
            .min_by(|a, b| {
                let d = |p: (f32, f32)| (p.0 - target.0).powi(2) + (p.1 - target.1).powi(2);
                d(*a).total_cmp(&d(*b))
            })
            .unwrap_or_else(|| panic!("no {role:?} named {control:?} near {near:?}"))
    };
    h.click_at(at);
    h.settle();
}

#[test]
fn board_groups_tasks_by_stage_and_moves_cards() {
    use tock::model::Stage;
    let mut store = preseeded_preset(tock::settings::StylePreset::Board);
    store.settings.style.page = tock::settings::Page::Board;
    let mut h = styled_app(store, false);
    let stage_count = |h: &Harness<Tock>, stage: Stage| {
        h.app
            .store()
            .tasks
            .iter()
            .filter(|task| task.effective_stage() == stage)
            .count()
    };
    assert_eq!(stage_count(&h, Stage::Todo), 5);
    assert_eq!(stage_count(&h, Stage::Doing), 1);
    assert_eq!(stage_count(&h, Stage::Done), 3);
    // The bar carries this page's own controls only: the page switch, no logo and no app name.
    assert!(h.find(Role::RadioButton, "Board").is_some());
    assert!(h.find(Role::RadioButton, "Task list").is_some());
    assert!(h.find(Role::Label, "Tock").is_none());
    assert!(h.all(Role::Label).iter().any(|n| n.name() == Some("To do")));
    assert!(
        h.all(Role::Label)
            .iter()
            .any(|n| n.name() == Some("In progress"))
    );
    assert!(h.all(Role::Label).iter().any(|n| n.name() == Some("Done")));

    // Start moves a todo card into Doing.
    click_near(&mut h, "准备季度复盘材料", Role::Button, "Start");
    assert_eq!(task_titled(&h, "准备季度复盘材料").stage, Stage::Doing);
    assert_eq!(stage_count(&h, Stage::Todo), 4);
    assert_eq!(stage_count(&h, Stage::Doing), 2);

    // Pause moves the doing card back to Todo.
    click_near(&mut h, "准备季度复盘材料", Role::Button, "Pause");
    assert_eq!(task_titled(&h, "准备季度复盘材料").stage, Stage::Todo);
    assert_eq!(stage_count(&h, Stage::Todo), 5);

    // Checking a card completes it and moves it to Done; unchecking reopens it.
    click_near(
        &mut h,
        "读完《置身事内》第三章",
        Role::CheckBox,
        "读完《置身事内》第三章",
    );
    assert!(task_titled(&h, "读完《置身事内》第三章").done);
    assert_eq!(task_titled(&h, "读完《置身事内》第三章").stage, Stage::Done);
    assert_eq!(stage_count(&h, Stage::Done), 4);
    click_near(
        &mut h,
        "读完《置身事内》第三章",
        Role::CheckBox,
        "读完《置身事内》第三章",
    );
    assert!(!task_titled(&h, "读完《置身事内》第三章").done);
    assert_eq!(stage_count(&h, Stage::Todo), 5);

    // The project filter is a single dropdown: pick a project, then clear it again.
    h.click(Role::Button, "All");
    h.settle();
    h.click(Role::MenuItem, "学习");
    h.settle();
    assert_eq!(h.all(Role::CheckBox).len(), 1);
    assert!(h.find(Role::CheckBox, "读完《置身事内》第三章").is_some());
    // The trigger now carries the project name.
    h.click(Role::Button, "学习");
    h.settle();
    h.click(Role::MenuItem, "All");
    h.settle();
    assert_eq!(h.all(Role::CheckBox).len(), 9);

    // Per-column add opens the task sheet with that stage preselected.
    h.click(Role::Button, "Add task To do");
    h.settle();
    h.click(Role::TextInput, "Title");
    h.type_text("Board column task");
    h.click(Role::Button, "Create task");
    h.settle();
    let created = task_titled(&h, "Board column task");
    assert_eq!(created.stage, Stage::Todo);
    assert!(!created.done);
    assert_eq!(h.app.store().tasks.len(), 10);
}

#[test]
fn board_top_bar_switches_back_to_the_task_list() {
    let mut store = preseeded_preset(tock::settings::StylePreset::Board);
    store.settings.style.page = tock::settings::Page::Board;
    let mut h = styled_app(store, false);
    assert!(h.find(Role::Button, "Add task To do").is_some());
    h.click(Role::RadioButton, "Task list");
    h.settle();
    let settings = h.app.store().settings.clone();
    assert_eq!(settings.style.page, tock::settings::Page::List);
    // Navigation is not a style tweak: the preset stays put.
    assert_eq!(settings.style.preset, tock::settings::StylePreset::Board);
    assert!(h.find(Role::Button, "Add task To do").is_none());
    // The list header carries the same switch, so the board is one click away again.
    h.click(Role::RadioButton, "Board");
    h.settle();
    let settings = h.app.store().settings.clone();
    assert_eq!(settings.style.page, tock::settings::Page::Board);
    assert_eq!(settings.style.preset, tock::settings::StylePreset::Board);
    assert!(h.find(Role::Button, "Add task To do").is_some());
}

#[test]
fn follow_ups_can_be_submitted_from_the_task_sheet() {
    let mut h = app();
    let at = h.get(Role::Label, "预约年度体检").center();
    h.click_at(at);
    h.settle();
    assert!(h.find(Role::Dialog, "Task details").is_some());

    // The composer sits under the details and stays in view without scrolling.
    h.click(Role::TextInput, "Log today's progress…");
    h.type_text("Called the clinic, booked for Friday.");
    h.settle();
    h.click(Role::Button, "Add follow-up");
    h.settle();

    let task = task_titled(&h, "预约年度体检");
    assert_eq!(task.follow_ups.len(), 1);
    assert_eq!(
        task.follow_ups[0].text,
        "Called the clinic, booked for Friday."
    );
    assert_eq!(task.follow_ups[0].day, Some(Date::today()));
    assert!(h.find(Role::Dialog, "Task details").is_some());
    assert_eq!(
        h.get(Role::TextInput, "Log today's progress…").node.value(),
        Some("")
    );

    // A second note appends after the first and the list shows both, newest first.
    h.click(Role::TextInput, "Log today's progress…");
    h.type_text("Fasting starts at midnight.");
    h.settle();
    h.click(Role::Button, "Add follow-up");
    h.settle();
    let task = task_titled(&h, "预约年度体检");
    assert_eq!(task.follow_ups.len(), 2);
    assert_eq!(task.follow_ups[1].text, "Fasting starts at midnight.");
    assert!(
        h.find(Role::Label, "Called the clinic, booked for Friday.")
            .is_some()
    );
    assert!(h.find(Role::Label, "Fasting starts at midnight.").is_some());

    // Leaving the sheet keeps the notes; the row shows the count.
    h.key(Key::Escape);
    h.settle();
    assert_eq!(task_titled(&h, "预约年度体检").follow_ups.len(), 2);
    assert!(h.find(Role::Dialog, "Task details").is_none());
}

#[test]
fn long_follow_ups_wrap_over_multiple_lines() {
    let mut h = app();
    let at = h.get(Role::Label, "预约年度体检").center();
    h.click_at(at);
    h.settle();
    let text = "Visited the association today. They want one video a month starting in 2027 for 500 a month, and asked for fresher topics such as illegal gas lines and pipeline safety.";
    h.click(Role::TextInput, "Log today's progress…");
    h.type_text(text);
    h.settle();
    h.click(Role::Button, "Add follow-up");
    h.settle();
    let rect = h.get(Role::Label, text).rect();
    assert!(
        rect.h > 30.0,
        "wrapped follow-up text should be taller than one line, got {}",
        rect.h
    );
}

#[test]
fn setting_time_and_stage_in_the_task_sheet_reaches_the_store() {
    use tock::model::Stage;
    let mut h = app();
    let at = h.get(Role::Label, "预约年度体检").center();
    h.click_at(at);
    h.settle();
    // Time and duration stay behind one disclosure until asked for.
    assert!(h.find(Role::SpinButton, "Duration").is_none());
    h.click(Role::Button, "Time & duration · 14:00 · 45 min");
    h.settle();
    h.click(Role::RadioButton, "In progress");
    h.click(Role::SpinButton, "Duration");
    h.key(Key::Down);
    h.settle();
    h.click(Role::Button, "Save");
    h.settle();
    let task = task_titled(&h, "预约年度体检");
    assert_eq!(task.stage, Stage::Doing);
    assert!(!task.done);
    assert_eq!(task.duration_min, 30);
}

#[test]
fn the_schedule_section_starts_collapsed_for_a_task_without_a_time() {
    let mut h = app();
    let at = h.get(Role::Label, "给团队发周报").center();
    h.click_at(at);
    h.settle();
    assert!(h.find(Role::SpinButton, "Duration").is_none());
    h.click(Role::Button, "Time & duration · Not set");
    h.settle();
    assert!(h.find(Role::SpinButton, "Duration").is_some());
}

#[test]
fn sidebar_toggle_hides_and_shows_the_sidebar_and_rows_open_the_sheet() {
    use tock::settings::{Backdrop, Layout, SidebarMode};
    // The sidebar starts open with a toggle at its top.
    let mut h = styled_app(Store::seed(Date::today(), unix_now()), false);
    assert!(h.find(Role::Label, "Upcoming").is_some());
    assert!(h.find(Role::Button, "Settings").is_some());
    assert!(h.find(Role::Button, "Hide sidebar").is_some());

    // Hiding it swaps the toggle for the header's view switcher, and the choice sticks
    // without marking the style preset custom.
    let preset = h.app.store().settings.style.preset;
    h.click(Role::Button, "Hide sidebar");
    h.settle();
    assert_eq!(h.app.store().settings.style.sidebar, SidebarMode::Hidden);
    assert_eq!(h.app.store().settings.style.preset, preset);
    assert!(h.find(Role::Label, "Upcoming").is_none());
    assert!(h.find(Role::Button, "Show sidebar").is_some());
    assert!(h.find(Role::Button, "Switch view").is_some());
    h.click(Role::Button, "Switch view");
    h.settle();
    h.click(Role::MenuItem, "生活");
    h.settle();
    let view = h.app.store().settings.view;
    assert!(matches!(view, View::Project(_)));

    // The same toggle opens it back.
    h.click(Role::Button, "Show sidebar");
    h.settle();
    assert_eq!(h.app.store().settings.style.sidebar, SidebarMode::Full);
    assert!(h.find(Role::Label, "Upcoming").is_some());
    assert!(h.find(Role::Button, "Switch view").is_none());

    // Floating islands have no third module: a row click opens the task sheet.
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.style.layout = Layout::Bento;
    store.settings.style.backdrop = Backdrop::None;
    let mut h = styled_app(store, false);
    let at = h.get(Role::Label, "预约年度体检").center();
    h.click_at(at);
    h.settle();
    assert!(h.find(Role::Dialog, "Task details").is_some());
    assert!(h.find(Role::Button, "Save").is_some());
}

#[test]
fn sidebar_toggle_slides_closed_and_settles_back_open() {
    use tock::settings::SidebarMode;
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.lang = Lang::En;
    let mut h = Harness::with(
        Setup::new()
            .size(1080, 744)
            .motion(true)
            .theme(tock::theme::theme("winc-paper")),
        Tock::new(store, None),
    );
    h.ctx.set_locale(cpui::Locale::en());
    h.frame();
    let label_at = h.get(Role::Label, "Upcoming").center();
    let hide_at = h.get(Role::Button, "Hide sidebar").center();

    // The first frame after the click still draws the sidebar while it slides out.
    h.click_at(hide_at);
    assert_eq!(h.app.store().settings.style.sidebar, SidebarMode::Hidden);
    assert!(h.find(Role::Label, "Upcoming").is_some());
    assert!(!h.settle().repaint);
    assert!(h.find(Role::Label, "Upcoming").is_none());
    assert!(h.find(Role::Button, "Show sidebar").is_some());

    // Opening runs back to the same layout.
    h.click(Role::Button, "Show sidebar");
    assert_eq!(h.app.store().settings.style.sidebar, SidebarMode::Full);
    h.settle();
    assert_eq!(h.get(Role::Label, "Upcoming").center(), label_at);
    assert!(h.find(Role::Label, "Upcoming").is_some());
}

#[test]
fn command_palette_searches_and_runs_commands_tasks_and_presets() {
    let mut h = app();
    assert_eq!(h.app.store().settings.view, View::All);

    // ⌘K opens the palette with the query focused.
    h.shortcut(Shortcut::command('k'));
    h.settle();
    assert!(
        h.find(Role::TextInput, "Type a command or search tasks…")
            .is_some()
    );
    assert!(h.find(Role::Button, "New task").is_some());
    assert!(h.find(Role::Button, "Open settings").is_some());

    // Typing filters to matching views; Enter runs the highlighted row.
    h.type_text("upcoming");
    h.settle();
    assert!(h.find(Role::Button, "Upcoming").is_some());
    assert!(h.find(Role::Button, "New task").is_none());
    h.key(Key::Enter);
    h.settle();
    assert_eq!(h.app.store().settings.view, View::Upcoming);
    assert!(
        h.find(Role::TextInput, "Type a command or search tasks…")
            .is_none()
    );

    // Projects can be reached by their name; tasks by their title.
    h.shortcut(Shortcut::command('k'));
    h.settle();
    h.type_text("生活");
    h.settle();
    assert!(h.find(Role::Button, "Project · 生活").is_some());
    assert!(h.find(Role::Button, "买咖啡豆和燕麦奶").is_some());
    h.key(Key::Enter);
    h.settle();
    assert!(matches!(
        h.app.store().settings.view,
        View::Project(_) if h.app.store().project_name(match h.app.store().settings.view { View::Project(id) => id, _ => 0 }) == "生活"
    ));

    // A style preset can be applied straight from the palette without changing the view.
    let view_before = h.app.store().settings.view;
    h.shortcut(Shortcut::command('k'));
    h.settle();
    h.type_text("floating");
    h.settle();
    assert!(
        h.find(Role::Button, "Style B · Floating Greenhouse")
            .is_some()
    );
    h.click(Role::Button, "Style B · Floating Greenhouse");
    h.settle();
    let settings = h.app.store().settings.clone();
    assert_eq!(settings.style.preset, tock::settings::StylePreset::Bento);
    assert_eq!(settings.style.page, tock::settings::Page::List);
    assert_eq!(settings.style.layout, tock::settings::Layout::Bento);
    assert_eq!(settings.view, view_before);
    assert_eq!(settings.theme.as_deref(), Some("greenhouse"));
    assert!(
        h.find(Role::TextInput, "Type a command or search tasks…")
            .is_none()
    );

    // Opening a task result opens the full editor.
    h.shortcut(Shortcut::command('k'));
    h.settle();
    h.type_text("预约年度体检");
    h.settle();
    h.key(Key::Enter);
    h.settle();
    assert!(h.find(Role::Button, "Save").is_some());
    assert_eq!(
        h.get(Role::TextInput, "Title").node.value().as_deref(),
        Some("预约年度体检")
    );
    h.key(Key::Escape);
    h.settle();

    // Toggle appearance command changes the colour mode.
    let before = h.app.store().settings.mode;
    h.shortcut(Shortcut::command('k'));
    h.settle();
    h.click(Role::Button, "Toggle appearance (light / dark / system)");
    h.settle();
    assert_ne!(h.app.store().settings.mode, before);

    // Escape closes the palette without running anything.
    h.shortcut(Shortcut::command('k'));
    h.settle();
    h.key(Key::Escape);
    h.settle();
    assert!(
        h.find(Role::TextInput, "Type a command or search tasks…")
            .is_none()
    );
}
