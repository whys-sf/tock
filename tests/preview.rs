//! Development aid: renders a handful of scenes to PNG files for a visual check.
//! Run with `cargo test --test preview -- --ignored`; images go to `$TOCK_PREVIEW_DIR`
//! (default `/tmp/tock-preview/shots`). Not part of the normal test run.

use cpui::{App, Date, FontSpec, Shortcut, Ui};
use cpui_test::{Harness, Role, Setup, fonts};
use tock::app::{Tock, keymap, unix_now};
use tock::model::{Priority, Store, View};
use tock::settings::{Lang, ThemeMode};
use tock::theme;

fn setup(dark: bool) -> Setup {
    let mut f = fonts();
    // The test fonts cover Latin only; add a system font with Chinese glyphs for previews.
    if cfg!(target_os = "macos") {
        f.ui.push(FontSpec::Name("PingFang SC".into()));
        f.ui.push(FontSpec::Name("Hiragino Sans GB".into()));
    }
    // Register the display serif stack the Paper / Nocturne skins ask for.
    f.add(cpui::FontStack::proportional(vec![
        FontSpec::Name("Songti SC".into()),
        FontSpec::Name("STSong".into()),
        FontSpec::Name("Noto Serif SC".into()),
    ]));
    let theme = if dark {
        theme::theme("winc-night")
    } else {
        theme::theme("winc-paper")
    };
    Setup::new()
        .size(1080, 744)
        .theme(theme)
        .fonts(f)
        .motion(true)
}

fn seeded(lang: Lang, dark: bool) -> Store {
    let mut store = Store::seed(Date::today(), unix_now());
    store.settings.lang = lang;
    store.settings.mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    store
}

struct SettingsProbe(Tock);

impl App for SettingsProbe {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.0.ui_settings(ui);
    }
}

fn save<A: App>(harness: &Harness<A>, name: &str) {
    let image = harness.snapshot();
    let rgba: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8, 0xff])
        .collect();
    let png = cpui_render::png::encode(image.width, image.height, &rgba);
    let dir =
        std::env::var("TOCK_PREVIEW_DIR").unwrap_or_else(|_| "/tmp/tock-preview/shots".into());
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/{name}.png"), png).unwrap();
    println!("wrote {dir}/{name}.png");
}

/// Renders only the settings child window at its default size.
fn settings_harness(store: Store, lang: Lang, dark: bool) -> Harness<SettingsProbe> {
    settings_harness_at(store, lang, dark, 800.0, 560.0)
}

fn settings_harness_at(
    mut store: Store,
    lang: Lang,
    dark: bool,
    width: f32,
    height: f32,
) -> Harness<SettingsProbe> {
    store.settings.lang = lang;
    let mut harness = Harness::with(
        setup(dark).size(width, height),
        SettingsProbe(Tock::new(store, None)),
    );
    harness.ctx.set_keymap(keymap());
    harness.ctx.set_locale(match lang {
        Lang::Zh => cpui::Locale::zh_cn(),
        Lang::En => cpui::Locale::en(),
    });
    harness.frame();
    harness
}

fn harness(store: Store, lang: Lang, dark: bool) -> Harness<Tock> {
    let mut harness = Harness::with(setup(dark), Tock::new(store, None));
    harness.ctx.set_keymap(keymap());
    harness.ctx.set_locale(match lang {
        Lang::Zh => cpui::Locale::zh_cn(),
        Lang::En => cpui::Locale::en(),
    });
    harness.frame();
    harness
}

#[test]
#[ignore]
fn preview_scenes() {
    // Light, Chinese, all views.
    let mut h = harness(seeded(Lang::Zh, false), Lang::Zh, false);
    h.settle();
    save(&h, "p-all-light");

    h.shortcut(Shortcut::command('2'));
    h.settle();
    save(&h, "p-today-light");

    h.shortcut(Shortcut::command('4'));
    h.settle();
    save(&h, "p-completed-light");

    h.shortcut(Shortcut::command('3'));
    h.settle();
    save(&h, "p-upcoming-light");

    h.shortcut(Shortcut::command('1'));
    h.settle();
    // Search.
    let inputs = h.all(Role::TextInput);
    println!(
        "text inputs: {:?}",
        inputs
            .iter()
            .map(|e| e.name().map(str::to_string))
            .collect::<Vec<_>>()
    );
    let buttons = h.all(Role::Button);
    println!(
        "buttons: {:?}",
        buttons
            .iter()
            .map(|e| e.name().map(str::to_string))
            .collect::<Vec<_>>()
    );
    save(&h, "p-all-light-again");
    h.click(Role::Button, "新建任务");
    h.settle();
    save(&h, "p-new-task-light");
}

#[test]
#[ignore]
fn preview_other() {
    // Overview of every project, light and dark.
    let mut h = harness(seeded(Lang::Zh, false), Lang::Zh, false);
    h.shortcut(Shortcut::command('5'));
    h.settle();
    save(&h, "p-projects-light");

    // Quick-add project picker with its menu open.
    let mut h = harness(seeded(Lang::Zh, false), Lang::Zh, false);
    h.click(Role::Button, "工作");
    h.settle();
    save(&h, "p-picker-light");

    // Dark.
    let mut h = harness(seeded(Lang::Zh, true), Lang::Zh, true);
    h.settle();
    save(&h, "p-all-dark");
    h.shortcut(Shortcut::command('5'));
    h.settle();
    save(&h, "p-projects-dark");
    h.shortcut(Shortcut::command('1'));
    h.settle();
    h.shortcut(Shortcut::command('n').shift());
    h.settle();
    save(&h, "p-new-task-dark");
    h.key(cpui::Key::Escape);
    h.settle();
    let mut settings = settings_harness(seeded(Lang::Zh, true), Lang::Zh, true);
    settings.settle();
    save(&settings, "p-settings-dark");

    // Empty store, Today view.
    let mut store = Store::seed(Date::today(), unix_now());
    store.tasks.retain(|task| task.done);
    store.settings.view = View::All;
    store.settings.lang = Lang::Zh;
    let mut h = harness(store, Lang::Zh, false);
    h.settle();
    save(&h, "p-empty-list-light");

    // English.
    let mut h = harness(seeded(Lang::En, false), Lang::En, false);
    h.settle();
    save(&h, "p-all-en-light");

    // The settings child window: every page (General opens first).
    let mut h = settings_harness(seeded(Lang::Zh, false), Lang::Zh, false);
    h.settle();
    save(&h, "p-settings-general-light");
    for (label, name) in [
        ("外观", "p-settings-light"),
        ("宠物", "p-settings-pet-light"),
        ("AI", "p-settings-ai-light"),
        ("数据", "p-settings-data-light"),
        ("快捷键", "p-settings-shortcuts-light"),
        ("关于", "p-settings-about-light"),
    ] {
        let at = h
            .all(Role::Label)
            .into_iter()
            .filter(|item| item.name() == Some(label))
            .min_by(|a, b| a.center().0.total_cmp(&b.center().0))
            .expect("settings rail entry")
            .center();
        h.click_at(at);
        h.settle();
        save(&h, name);
    }
}

#[test]
#[ignore]
fn preview_interactions() {
    // Hover, toast with undo, and the edit sheet.
    let mut h = harness(seeded(Lang::Zh, false), Lang::Zh, false);
    h.move_to((620.0, 220.0));
    h.settle();
    save(&h, "p-hover-light");
    let trash: Vec<_> = h
        .all(Role::Button)
        .into_iter()
        .filter(|b| b.name() == Some("删除任务"))
        .collect();
    println!("trash buttons: {}", trash.len());
    if let Some(button) = trash.first() {
        h.click_at(button.center());
        h.settle();
        save(&h, "p-toast-light");
    }

    let mut h = harness(seeded(Lang::Zh, false), Lang::Zh, false);
    h.click_at((640.0, 220.0));
    h.settle();
    save(&h, "p-edit-sheet-light");

    // Search.
    let mut h = harness(seeded(Lang::Zh, false), Lang::Zh, false);
    h.click_at((800.0, 53.0));
    h.type_text("周报");
    h.settle();
    save(&h, "p-search-light");

    // New list dialog.
    let mut h = harness(seeded(Lang::Zh, false), Lang::Zh, false);
    h.click(Role::Button, "新建项目");
    h.settle();
    save(&h, "p-list-dialog-light");
}

#[test]
#[ignore]
fn preview_follow_ups() {
    let mut store = seeded(Lang::Zh, false);
    let id = store.tasks[2].id;
    let today = Date::today();
    store.add_follow_up(
        id,
        "打通了体检中心电话，周五上午 9 点有号。",
        today.add_days(-2),
        10 * 60 + 15,
        unix_now() - 2 * 86_400,
    );
    store.add_follow_up(
        id,
        "已预约周五 9:00，记得前一天晚上 10 点后禁食。",
        today.add_days(-1),
        16 * 60 + 40,
        unix_now() - 86_400,
    );
    store.add_follow_up(id, "确认了地址和停车位。", today, 9 * 60 + 5, unix_now());
    let mut h = harness(store, Lang::Zh, false);
    let at = h.get(Role::Label, "预约年度体检").center();
    h.click_at(at);
    h.settle();
    save(&h, "p-follow-ups-top");
    let sheet = h.get(Role::Dialog, "任务详情").center();
    h.scroll_at(sheet, 0.0, 700.0);
    h.settle();
    save(&h, "p-follow-ups-details");
}

#[test]
#[ignore]
fn preview_context_menu() {
    let mut h = harness(seeded(Lang::Zh, false), Lang::Zh, false);
    let label = h.get(Role::Label, "给团队发周报").center();
    println!("label center {label:?}");
    h.secondary_click_at(label);
    h.settle();
    let item = h.get(Role::MenuItem, "移到项目").center();
    println!("submenu item center {item:?}");
    save(&h, "p-context-menu");
    h.move_to(item);
    h.settle();
    save(&h, "p-context-hover");
    let names: Vec<_> = h
        .all(Role::MenuItem)
        .into_iter()
        .filter_map(|e| e.name().map(str::to_string))
        .collect();
    println!("items after hover: {names:?}");
}

#[test]
#[ignore]
fn preview_sizes() {
    // The smallest window the app allows.
    let mut store = seeded(Lang::Zh, false);
    store.settings.mode = ThemeMode::Light;
    let mut h = Harness::with(setup(false).size(880, 600), Tock::new(store, None));
    h.ctx.set_keymap(keymap());
    h.ctx.set_locale(cpui::Locale::zh_cn());
    h.settle();
    save(&h, "p-min-light");
    // The settings window at its smallest size.
    let mut settings = settings_harness_at(seeded(Lang::Zh, false), Lang::Zh, false, 800.0, 560.0);
    settings.settle();
    save(&settings, "p-min-settings");
    h.shortcut(Shortcut::command('n').shift());
    h.settle();
    save(&h, "p-min-new-task");

    // A long list, to see the scrollbar and row rhythm.
    let mut store = seeded(Lang::Zh, false);
    store.settings.mode = ThemeMode::Light;
    for i in 0..26 {
        store.add_task(
            format!("整理第 {} 份项目资料并归档", i + 1),
            if i % 3 == 0 {
                format!("来自共享盘 / 2026 / 第 {} 批", i + 1)
            } else {
                String::new()
            },
            1 + (i % 3) as u64,
            [Priority::Low, Priority::None, Priority::Medium][i % 3],
            None,
            unix_now() - i as i64 * 60,
        );
    }
    let mut h = harness(store, Lang::Zh, false);
    h.settle();
    save(&h, "p-many-light");
}

struct PetProbe(Tock);

impl App for PetProbe {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.0.ui_pet(ui);
    }
}

/// Renders the floating pet reminder and input card for a visual check.
#[test]
#[ignore]
fn preview_pet() {
    let mut store = seeded(Lang::Zh, false);
    store.settings.pet.enabled = true;
    store.pet_reminded_on = None;
    let mut app = Tock::new(store, None);
    app.set_pet_clock(&Date::today().to_string(), 9 * 60);
    let mut h = Harness::with(setup(false).size(396, 172), PetProbe(app));
    h.ctx.set_keymap(keymap());
    h.ctx.set_locale(cpui::Locale::zh_cn());
    h.frame();
    save(&h, "p-pet-reminder");

    let mut store = seeded(Lang::Zh, false);
    store.settings.pet.enabled = true;
    store.pet_reminded_on = Some(Date::today().to_string());
    let mut h = Harness::with(
        setup(false).size(396, 132),
        PetProbe(Tock::new(store, None)),
    );
    h.ctx.set_keymap(keymap());
    h.ctx.set_locale(cpui::Locale::zh_cn());
    h.frame();
    h.click(Role::Button, "黏土狐");
    h.settle();
    save(&h, "p-pet-input");
}

/// Renders the main view with each built-in Antigravity-style theme pack.
#[test]
#[ignore]
fn preview_theme_packs() {
    for pack in tock::theme_pack::builtins() {
        let mut store = seeded(Lang::Zh, false);
        store.settings.theme = Some(pack.id.clone());
        store.settings.lang = Lang::Zh;
        let themes = tock::app::store_themes(&store, &[]);
        let mut h = harness(store, Lang::Zh, false);
        h.ctx.set_appearance(cpui::Appearance::Light);
        h.ctx.set_themes(themes.0, themes.1);
        h.advance(std::time::Duration::from_millis(250));
        save(&h, &format!("p-theme-{}", pack.id));
        let mut store = seeded(Lang::Zh, true);
        store.settings.theme = Some(pack.id.clone());
        store.settings.lang = Lang::Zh;
        let themes = tock::app::store_themes(&store, &[]);
        let mut h = harness(store, Lang::Zh, true);
        h.ctx.set_appearance(cpui::Appearance::Dark);
        h.ctx.set_themes(themes.0, themes.1);
        h.advance(std::time::Duration::from_millis(250));
        save(&h, &format!("p-theme-{}-dark", pack.id));
    }
}

/// Renders the main view for each curated style preset in light and dark, plus the full
/// appearance settings page.
#[test]
#[ignore]
fn preview_style_presets() {
    for preset in tock::settings::StylePreset::CURATED {
        for dark in [false, true] {
            let mut store = seeded(Lang::Zh, dark);
            tock::style::apply_preset(&mut store.settings, preset);
            store.settings.mode = if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            store.settings.lang = Lang::Zh;
            let themes = tock::app::store_themes(&store, &[]);
            let mut h = harness(store, Lang::Zh, dark);
            h.ctx.set_appearance(if dark {
                cpui::Appearance::Dark
            } else {
                cpui::Appearance::Light
            });
            h.ctx.set_themes(themes.0, themes.1);
            h.advance(std::time::Duration::from_millis(400));
            h.settle();
            save(
                &h,
                &format!(
                    "p-style-{}-{}",
                    preset.key(),
                    if dark { "dark" } else { "light" }
                ),
            );
        }
    }
    // The appearance page as users first see it: presets, colour mode and one folded row.
    let mut store = seeded(Lang::Zh, false);
    store.settings.mode = ThemeMode::Light;
    store.settings.lang = Lang::Zh;
    let mut h = settings_harness_at(store, Lang::Zh, false, 800.0, 560.0);
    let at = h
        .all(Role::Label)
        .into_iter()
        .filter(|item| item.name() == Some("外观"))
        .min_by(|a, b| a.center().0.total_cmp(&b.center().0))
        .expect("appearance rail entry")
        .center();
    h.click_at(at);
    h.settle();
    save(&h, "p-style-settings-light");
    let mut store = seeded(Lang::Zh, true);
    store.settings.mode = ThemeMode::Dark;
    store.settings.lang = Lang::Zh;
    let mut h = settings_harness_at(store, Lang::Zh, true, 800.0, 560.0);
    let at = h
        .all(Role::Label)
        .into_iter()
        .filter(|item| item.name() == Some("外观"))
        .min_by(|a, b| a.center().0.total_cmp(&b.center().0))
        .expect("appearance rail entry")
        .center();
    h.click_at(at);
    h.settle();
    save(&h, "p-style-settings-dark");

    // The expanded advanced section with every custom control (a tall window for the preview).
    let mut store = seeded(Lang::Zh, false);
    store.settings.mode = ThemeMode::Light;
    store.settings.lang = Lang::Zh;
    let mut h = settings_harness_at(store, Lang::Zh, false, 800.0, 1200.0);
    let at = h
        .all(Role::Label)
        .into_iter()
        .filter(|item| item.name() == Some("外观"))
        .min_by(|a, b| a.center().0.total_cmp(&b.center().0))
        .expect("appearance rail entry")
        .center();
    h.click_at(at);
    h.settle();
    h.click(Role::Button, "高级自定义");
    h.settle();
    save(&h, "p-style-settings-advanced-light");
    let mut store = seeded(Lang::Zh, true);
    store.settings.mode = ThemeMode::Dark;
    store.settings.lang = Lang::Zh;
    let mut h = settings_harness_at(store, Lang::Zh, true, 800.0, 1200.0);
    let at = h
        .all(Role::Label)
        .into_iter()
        .filter(|item| item.name() == Some("外观"))
        .min_by(|a, b| a.center().0.total_cmp(&b.center().0))
        .expect("appearance rail entry")
        .center();
    h.click_at(at);
    h.settle();
    h.click(Role::Button, "高级自定义");
    h.settle();
    save(&h, "p-style-settings-advanced-dark");
}

#[test]
#[ignore]
fn preview_command_palette() {
    let mut h = harness(seeded(Lang::Zh, false), Lang::Zh, false);
    h.settle();
    h.shortcut(Shortcut::command('k'));
    h.settle();
    save(&h, "p-command-palette");
}
