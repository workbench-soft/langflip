//! macOS: a session event tap, events posted back to the session for the fix.
//!
//! The tap, the tray and the timer all run on the main run loop, so state sits in a
//! thread-local, as on Windows.

mod imports;
use imports::*;

/// Marks the events Langflip posts, so the tap lets them through. "LF" and a kind.
const TAG_OWN: i64 = 0x4C46_0001;
/// The last event of a fix. Keys held during the fix replay once it arrives.
const TAG_END: i64 = 0x4C46_0002;
/// A held key posted again. The tap treats it as typing.
const TAG_REPLAY: i64 = 0x4C46_0003;
/// A key code no Mac keyboard sends, used only for the end marker. The tap drops it.
const KEY_MARKER: u16 = 0x7F;

struct State {
    engine: Engine,
    settings: Settings,
    /// The front app and whether it is excluded.
    front_pid: i32,
    skip_app: bool,
    /// A fix is on its way. Until its end marker arrives, typed keys wait in `held`.
    pending: bool,
    held: Vec<(u16, bool, CGEventFlags)>,
    last_end_key: u16,
    tray: Option<Tray>,
    tap: Option<CGEventTap<'static>>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.borrow_mut().as_mut().map(f))
}

mod startup;
pub use startup::run;
mod actions;
use actions::*;
mod autostart;
use autostart::*;
mod configuration;
use configuration::*;
mod keys;
use keys::*;
mod events;
use events::*;
mod keyboard;
use keyboard::*;
mod front_app;
use front_app::*;
mod send;
use send::*;
mod layouts;
use layouts::*;
mod foreign;
use foreign::*;
mod permissions;
pub use permissions::permission_status;
use permissions::*;
