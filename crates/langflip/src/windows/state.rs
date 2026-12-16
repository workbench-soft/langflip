use super::*;

/// A key press or release swallowed while a fix was being typed.
#[derive(Clone, Copy)]
pub(super) struct Held {
    pub(super) vk: u16,
    pub(super) scan: u16,
    pub(super) up: bool,
    pub(super) extended: bool,
}

/// A layout switch from the tray, waiting for its window to take the front.
pub(super) struct Switch {
    pub(super) window: HWND,
    pub(super) to: Lang,
    pub(super) timer: usize,
    pub(super) ticks: u32,
}

pub(super) struct State {
    pub(super) engine: Engine,
    pub(super) settings: Settings,
    pub(super) self_elevated: bool,
    /// The window in front is excluded or elevated, or its focus is a password field.
    pub(super) skip_window: bool,
    /// The window in front runs as admin and Langflip doesn't, so the hooks see none of its keys.
    pub(super) above: bool,
    pub(super) password: bool,
    /// A key went by while the state was in use, so the screen holds more of the word than the
    /// engine. The word gets no fix until its end key.
    pub(super) skip_word: bool,
    /// The layout the last fix switched to, and when. A busy window takes it late, and until then
    /// the keys typed in it already land in that layout.
    pub(super) expect: Option<(Lang, Instant)>,
    /// The fix and the end key to type after it, if any.
    pub(super) queued: Option<(Fix, Option<u16>)>,
    /// The end key of the last finished word, for Undo and the manual fix.
    pub(super) last_end_vk: VIRTUAL_KEY,
    pub(super) last_focus: (isize, i32, i32),
    /// Windows input timestamp of the first key in a fresh, tracked word.
    pub(super) word_started_at: Option<u32>,
    /// The foreground window whose input context is currently tracked.
    pub(super) foreground: Option<HWND>,
    pub(super) foreground_app: Option<String>,
    /// The last window in front other than the taskbar, which a tray click brings to the front.
    pub(super) target: HWND,
    pub(super) switch: Option<Switch>,
    pub(super) tray: Option<Tray>,
    /// Reads the word before the caret once the word being typed got lost.
    pub(super) caret: Caret,
    /// The latest read asked for. An older answer comes too late and is dropped.
    pub(super) caret_id: u64,
    /// The lists the exceptions window saves arrive here.
    pub(super) lists: (
        Sender<crate::exceptions::Lists>,
        Receiver<crate::exceptions::Lists>,
    ),
}
