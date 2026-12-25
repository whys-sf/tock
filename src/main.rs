//! Tock: a calm, local-first todo app in Rust, drawn on the CPU with CPUI.
//!
//! Run with `cargo run --release`. The data file lives in the platform's application data
//! folder (override with `TOCK_DATA_DIR`).

use tock::app::{self, Tock};
use tock::model::{Store, View};

fn main() -> Result<(), cpui::Error> {
    let path = app::default_store_path();
    let today = cpui::Date::today();
    let now = app::unix_now();
    // Load the saved document, or start with sample tasks on the very first run.
    let mut store = match Store::load(&path) {
        Some(store) => store,
        None => {
            let store = Store::seed(today, now);
            let _ = store.save(&path);
            store
        }
    };
    // A remembered list view falls back to all tasks when that list is gone.
    if let View::Project(id) = store.settings.view
        && store.project(id).is_none()
    {
        store.settings.view = View::All;
    }

    // The app runs in the background so the tray can bring the main window back after it
    // was closed; the first `update` opens the main window with these options. User themes
    // live in the `themes/` folder beside `tock.json` (legacy inline ones are migrated).
    let mut custom_themes = store.settings.themes.clone();
    custom_themes.extend(tock::theme_pack::scan_external(&tock::theme_pack::themes_dir(&path)).0);
    let options = app::window_options(&store, &custom_themes, None, None);
    cpui::run_in_background(options, Tock::new(store, Some(path)))
}
