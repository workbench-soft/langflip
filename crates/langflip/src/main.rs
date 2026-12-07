//! Langflip: fixes words typed in the wrong keyboard layout, Russian and English.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(all(windows, debug_assertions))]
mod accessibility_fixture;
#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod caret;
#[cfg(windows)]
mod dialog;
#[cfg(windows)]
mod exceptions;
mod language;
#[cfg(windows)]
mod log;
mod settings;
mod settings_ui;
#[cfg(windows)]
mod show;
#[cfg(windows)]
mod theme;
mod tray;
#[cfg(windows)]
mod update;
#[cfg(windows)]
mod welcome;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use langflip_core::{Engine, Model};

rust_i18n::i18n!("locales", fallback = "en");

static MODEL: &[u8] = include_bytes!("../../../model/langflip.model");

fn main() {
    #[cfg(all(windows, debug_assertions))]
    if accessibility_fixture::run() {
        return;
    }
    if settings_ui::preview_requested() {
        return;
    }
    #[cfg(windows)]
    log::log_crashes();
    let (settings, first_start) = settings::Settings::load_first();
    language::apply(settings.language.as_deref());
    let model = Model::from_bytes(MODEL).expect("the embedded model is valid");
    let engine = Engine::new(model, settings.keep_set(), settings.fix_set());

    #[cfg(windows)]
    {
        windows::run(engine, settings, first_start);
        // Every way out of run, a second copy that gives up included, keeps its last log lines.
        log::flush();
    }
    #[cfg(target_os = "macos")]
    macos::run(engine, settings, first_start);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (engine, settings, first_start);
        eprintln!("langflip runs on Windows and macOS only");
    }
}
