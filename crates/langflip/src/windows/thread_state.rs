use super::*;

thread_local! {
    pub(super) static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    /// A hook call found the state in use, so the word being typed missed a key.
    pub(super) static MISSED: Cell<Option<HWND>> = const { Cell::new(None) };
    /// A fix is on its way. Until its end marker arrives, typed keys wait in `HELD`.
    /// These live outside the state, so the hook holds keys even while the state is in use.
    pub(super) static PENDING: Cell<bool> = const { Cell::new(false) };
    /// When the fix was queued, so a fix that got stuck lets the keys go.
    pub(super) static PENDING_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    pub(super) static HELD: RefCell<Vec<Held>> = const { RefCell::new(Vec::new()) };
    /// End markers on their way, counting a queued fix. Keys wait until the last one arrives.
    pub(super) static MARKERS: Cell<u32> = const { Cell::new(0) };
    /// The timer that checks whether the window took the new layout, so held keys can replay.
    pub(super) static REPLAY_TIMER: Cell<usize> = const { Cell::new(0) };
    /// The timer that reads the layout for the tray icon, 0 while the PC is idle.
    pub(super) static POLL_TIMER: Cell<usize> = const { Cell::new(0) };
    /// Layout reads left before the timer stops.
    pub(super) static QUIET_TICKS: Cell<u32> = const { Cell::new(0) };
    /// The autostart rewrite of this start, which a tray toggle waits for.
    pub(super) static AUTOSTART: RefCell<Option<std::thread::JoinHandle<()>>> = const { RefCell::new(None) };
}

/// Runs `f` on the state, or returns None when the state is in use.
///
/// Windows calls the hooks on this thread while a call such as `Shell_NotifyIconW` waits on
/// another process. A second borrow there would panic, and a panic in a hook ends Langflip.
/// The word that missed the key starts again at the next call.
pub(super) fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    borrow_state(f, true)
}

/// Retryable notifications did not lose a key when their state borrow fails.
pub(super) fn with_state_if_available<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    borrow_state(f, false)
}

fn borrow_state<R>(f: impl FnOnce(&mut State) -> R, mark_missed: bool) -> Option<R> {
    STATE.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            if mark_missed {
                MISSED.set(Some(unsafe { GetForegroundWindow() }));
            }
            return None;
        };
        let s = state.as_mut()?;
        if MISSED
            .take()
            .is_some_and(|hwnd| hwnd == unsafe { GetForegroundWindow() })
        {
            sync_foreground(s);
            drop_word(s, "the hook missed a key");
            s.skip_word = true;
        }
        Some(f(s))
    })
}
