use super::*;

/// Starts the layout reads again, or keeps them going.
pub(super) fn wake_poll() {
    QUIET_TICKS.set(POLL_TICKS);
    if POLL_TIMER.get() == 0 {
        POLL_TIMER.set(unsafe { SetTimer(None, 0, POLL_MS, None) });
    }
}

pub(super) fn poll_tick() {
    release_stuck_fix();
    check_hooks();
    with_state(reload_settings);
    // Until the switch lands, the window still reports the old layout.
    if with_state(|s| s.switch.is_none()) == Some(true) {
        let lang = target().and_then(window_lang);
        with_state(|s| s.tray.as_ref().map(|t| t.set_lang(lang)));
    }
    let left = QUIET_TICKS.get().saturating_sub(1);
    QUIET_TICKS.set(left);
    // A fix on its way keeps the timer, which lets its keys go if it gets stuck. An admin window
    // in front keeps it too, since its layout keys pass the hooks unseen.
    if left == 0 && !PENDING.get() && with_state(|s| s.above) != Some(true) {
        let _ = unsafe { KillTimer(None, POLL_TIMER.replace(0)) };
    }
}
