use super::*;

/// Lets the keyboard go when a fix got stuck, since the hook holds each key until the fix ends.
///
/// A menu's message loop drops the posted fix, and a switch to the secure desktop drops the
/// end marker.
pub(super) fn release_stuck_fix() {
    let late = PENDING_AT.get().is_none_or(|t| t.elapsed() >= STUCK_FIX);
    if !PENDING.get() || !late {
        return;
    }
    let stuck = with_state(|s| {
        debug(format_args!("stuck fix, queued {}", s.queued.is_some()));
        // The queued fix sends the one marker still to come.
        MARKERS.set(u32::from(s.queued.is_some()));
        s.queued.is_some()
    });
    match stuck {
        // The held keys kept the screen as the fix expects it, so the fix still fits.
        Some(true) => apply_queued_fix(),
        Some(false) => replay_held(),
        None => {}
    }
}

/// Types the held keys again, then an end marker, once the last marker came back.
pub(super) fn replay_held() {
    if MARKERS.get() > 0 {
        return;
    }
    if HELD.with_borrow(Vec::is_empty) {
        PENDING.set(false);
        return;
    }
    // The window switches its layout on its own thread. Keys sent before that land in the old one.
    // The wait runs on a timer, so the hook keeps holding the keys typed meanwhile.
    let waiting = with_state(|s| {
        s.expect
            .is_some_and(|(lang, at)| current_lang() != Some(lang) && at.elapsed() < LAYOUT_WAIT)
    });
    if waiting == Some(true) {
        if REPLAY_TIMER.get() == 0 {
            REPLAY_TIMER.set(unsafe { SetTimer(None, 0, 10, None) });
        }
        return;
    }
    let timer = REPLAY_TIMER.replace(0);
    if timer != 0 {
        let _ = unsafe { KillTimer(None, timer) };
    }
    let held = HELD.take();
    debug(format_args!("replay {} held key events", held.len()));
    let mut inputs: Vec<INPUT> = held.iter().map(replay_input).collect();
    inputs.push(key_input(VK_MARKER, 0, KEYEVENTF_KEYUP, TAG_END));
    MARKERS.set(1);
    PENDING_AT.set(Some(Instant::now()));
    let sent = unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        MARKERS.set(0);
        PENDING.set(false);
    }
}

/// The event that types a held key again.
pub(super) fn replay_input(h: &Held) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if h.up {
        flags |= KEYEVENTF_KEYUP;
    }
    if h.extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    // Another app's character goes out as that character, not as a key.
    if h.vk == VK_PACKET.0 {
        return key_input(0, h.scan, flags | KEYEVENTF_UNICODE, TAG_REPLAY);
    }
    key_input(h.vk, h.scan, flags, TAG_REPLAY)
}
