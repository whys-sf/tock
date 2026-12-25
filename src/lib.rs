//! Tock: a calm, local-first todo app in Rust, drawn on the CPU with CPUI.
//!
//! The crate is split into the data model (model), preferences (settings), the color themes
//! (theme), the interface words (i18n), custom drawing (art) and the application (app).

pub mod ai;
pub mod app;
pub mod art;
pub mod i18n;
#[cfg(target_os = "macos")]
pub mod mac_window;
pub mod model;
pub mod pet;
pub mod pet_sheet;
pub mod plugins;
pub mod settings;
pub mod style;
pub mod theme;
pub mod theme_pack;
pub mod tray;
pub mod wallpaper;
