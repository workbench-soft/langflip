use super::*;

pub(super) unsafe extern "system" fn mouse_hook(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0
        && matches!(
            wparam.0 as u32,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
        )
    {
        // A click on the language bar switches the layout, and a click on the tray icon waits
        // 500 ms for a second one.
        wake_poll();
        with_state(|s| {
            lose_word(s, "click");
            s.skip_word = false;
        });
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

pub(super) unsafe extern "system" fn win_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    // Each window keeps a layout of its own.
    wake_poll();
    if event == EVENT_SYSTEM_FOREGROUND {
        foreground_changed();
    } else if event == EVENT_OBJECT_FOCUS {
        let password = unsafe { is_protected(hwnd, object, child) };
        debug(format_args!(
            "focus {hwnd:?} {object} {child} password {password}"
        ));
        with_state(|s| {
            s.password = password;
            // Some apps repeat the focus event for the same field, which keeps the word.
            let focus = (hwnd.0 as isize, object, child);
            if s.last_focus != focus {
                s.last_focus = focus;
                lose_word(s, "focus");
                s.skip_word = false;
            }
        });
    }
}

/// The focused object reports itself as protected: a password field.
pub(super) unsafe fn is_protected(hwnd: HWND, object: i32, child: i32) -> bool {
    let mut acc: Option<IAccessible> = None;
    let mut var = VARIANT::default();
    unsafe {
        if AccessibleObjectFromEvent(hwnd, object as u32, child as u32, &mut acc, &mut var).is_err()
        {
            return false;
        }
        let Some(acc) = acc else { return false };
        match acc.get_accState(&var) {
            Ok(state) => {
                i32::try_from(&state).is_ok_and(|v| v as u32 & STATE_SYSTEM_PROTECTED != 0)
            }
            Err(_) => false,
        }
    }
}
