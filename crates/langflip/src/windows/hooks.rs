use super::*;

pub(super) unsafe extern "system" fn keyboard_hook(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        // A layout key such as Alt+Shift or Win+Space switches the layout of the window in front.
        wake_poll();
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        hook_called(info.time);
        let down = wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN;
        if dispatch_key(info, down) {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Non-word events must not mark the buffer as missing a key during a busy state borrow.
pub(super) fn dispatch_key(info: &KBDLLHOOKSTRUCT, down: bool) -> bool {
    if let Some(swallow) = hold_key(info, down) {
        return swallow;
    }
    if !down || is_modifier(VIRTUAL_KEY(info.vkCode as u16)) {
        return false;
    }
    with_state(|s| {
        sync_foreground(s);
        let swallow = on_key(s, info, down);
        save_lists(s);
        swallow
    })
    .unwrap_or(false)
}

/// Lets the events of a fix through and holds typed keys while a fix is on its way.
/// Returns true to swallow the event, or None for a key the engine reads.
pub(super) fn hold_key(info: &KBDLLHOOKSTRUCT, down: bool) -> Option<bool> {
    match info.dwExtraInfo {
        TAG_OWN => return Some(false),
        TAG_END => {
            // Keys held until now go out with a marker of their own, and keys pressed while they
            // replay wait behind it. Otherwise a busy PC types them ahead of the held ones.
            let left = MARKERS.get().saturating_sub(1);
            MARKERS.set(left);
            if left == 0 {
                post(WM_APP_REPLAY);
            }
            return Some(true);
        }
        // A held key that started a fix of its own. The keys replayed after it would reach the
        // app ahead of that fix, so they wait for it too. The replay's own marker counts as one.
        TAG_REPLAY if MARKERS.get() <= 1 => return None,
        _ => {}
    }
    if !PENDING.get() {
        return None;
    }
    HELD.with_borrow_mut(|h| {
        h.push(Held {
            vk: info.vkCode as u16,
            scan: info.scanCode as u16,
            up: !down,
            extended: info.flags.0 & LLKHF_EXTENDED.0 != 0,
        })
    });
    Some(true)
}
