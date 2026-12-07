//! The tray icon and its menu, the same on both systems.

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use langflip_core::Lang;
use rust_i18n::t;

use crate::language::{self, LANGUAGES};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub enum Action {
    Enable(bool),
    SwitchLayout,
    Autostart(bool),
    /// The person clicked a word in the «Исключения» submenu.
    RemoveKeepWord(String),
    /// The person asked for the window that edits both word lists.
    EditExceptions,
    /// The person picked a menu language. `None` follows the system.
    SetLanguage(Option<String>),
    OpenSettings,
    Quit,
}

pub struct Tray {
    #[cfg(all(windows, debug_assertions))]
    fixture_menu: Menu,
    icon: TrayIcon,
    enabled: CheckMenuItem,
    problem: MenuItem,
    blocked: RefCell<Option<String>>,
    autostart: CheckMenuItem,
    keep_words: Submenu,
    edit: MenuItem,
    language: Submenu,
    /// «System language», then a row per language in [`LANGUAGES`].
    languages: Vec<CheckMenuItem>,
    open: MenuItem,
    quit: MenuItem,
    /// What the icon shows now, so a timer tick with no change skips the redraw.
    shown: Cell<(bool, Option<Lang>)>,
    /// A left click that waits to see whether a second one makes it a double click.
    click: Cell<Option<Instant>>,
}

/// The menu id of a word in the «Исключения» submenu starts with this.
const KEEP_ID: &str = "keep:";
/// The menu id of a row in the Language submenu: this, then the code. The code is empty for the system.
const LANG_ID: &str = "lang:";
/// The Windows default double click time.
const DOUBLE_CLICK: Duration = Duration::from_millis(500);

#[cfg(all(windows, debug_assertions))]
mod accessibility;
mod create;
mod display;
mod events;
mod icons;
mod labels;
mod locale;
mod problem;
mod words;
use icons::icon;
#[cfg(test)]
use icons::rgba;
use labels::tooltip;
#[cfg(test)]
mod tests;
