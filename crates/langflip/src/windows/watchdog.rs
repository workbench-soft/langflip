//! Windows drops a low-level hook whose call runs past `LowLevelHooksTimeout`, and tells no one.
//! Input newer than the last hook call shows the hooks are gone, so they go in again.

use super::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{HHOOK, UnhookWindowsHookEx};

/// Input this much newer than the last hook call means Windows dropped the hooks.
const LOST_AFTER_MS: u32 = 1000;

thread_local! {
    static HOOKS: Cell<(HHOOK, HHOOK)> = const { Cell::new((HHOOK(std::ptr::null_mut()), HHOOK(std::ptr::null_mut()))) };
    /// The tick count of the last keyboard or mouse hook call.
    static LAST_CALL: Cell<u32> = const { Cell::new(0) };
}

/// The hooks ran: `time` is the event's tick count.
pub(super) fn hook_called(time: u32) {
    LAST_CALL.set(time);
}

/// Sets the keyboard and mouse hooks, in place of any set before. False when Windows refused.
pub(super) fn set_hooks() -> bool {
    unsafe {
        let (kb, mouse) = HOOKS.get();
        for hook in [kb, mouse].into_iter().filter(|h| !h.is_invalid()) {
            let _ = UnhookWindowsHookEx(hook);
        }
        let kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0);
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), None, 0);
        HOOKS.set((
            kb.clone().unwrap_or_default(),
            mouse.clone().unwrap_or_default(),
        ));
        LAST_CALL.set(last_input().unwrap_or_default());
        kb.is_ok() && mouse.is_ok()
    }
}

/// Sets the hooks again when input reached Windows but not them.
pub(super) fn check_hooks() {
    // An admin window in front gets its keys past the hooks.
    if with_state_if_available(|s| s.above) != Some(false) {
        return;
    }
    let Some(input) = last_input() else {
        return;
    };
    if lost(input, LAST_CALL.get()) {
        let set = set_hooks();
        debug(format_args!("hooks lost, set again: {set}"));
    }
}

fn last_input() -> Option<u32> {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe { GetLastInputInfo(&mut info) }
        .as_bool()
        .then_some(info.dwTime)
}

/// The tick count wraps after 49 days, so the gap counts as signed.
fn lost(input: u32, call: u32) -> bool {
    input.wrapping_sub(call) as i32 > LOST_AFTER_MS as i32
}

#[cfg(test)]
mod tests {
    use super::lost;

    #[test]
    fn input_past_the_hooks_means_they_are_gone() {
        assert!(lost(5000, 3000));
        assert!(!lost(3500, 3000));
        assert!(!lost(3000, 5000));
        assert!(lost(1500, u32::MAX - 100));
        assert!(!lost(u32::MAX - 100, 1500));
    }
}
