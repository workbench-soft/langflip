use super::*;
use windows::Win32::UI::WindowsAndMessaging::MSLLHOOKSTRUCT;

mod variant;
use variant::OwnedVariant;

pub(super) unsafe extern "system" fn mouse_hook(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        hook_called(info.time);
    }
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
    time: u32,
) {
    // Each window keeps a layout of its own.
    wake_poll();
    check_hooks();
    if event == EVENT_SYSTEM_FOREGROUND {
        foreground_changed();
    } else if event == EVENT_OBJECT_FOCUS
        && let Some(root) = foreground_root(hwnd)
    {
        let password = unsafe { is_protected(hwnd, object, child) };
        debug(format_args!(
            "focus {hwnd:?} {object} {child} password {password}"
        ));
        with_state(|s| {
            sync_foreground(s);
            if s.foreground == Some(root) {
                update_focus(s, (hwnd.0 as isize, object, child), password, time);
            }
        });
    }
}

/// A delayed notification must not discard keys typed after the actual focus change.
pub(super) fn update_focus(s: &mut State, focus: (isize, i32, i32), password: bool, time: u32) {
    let changed = s.last_focus != focus || s.password != password;
    s.password = password;
    if !changed {
        return;
    }
    s.last_focus = focus;
    // WinEvent and keyboard timestamps use the same wrapping Windows tick clock.
    // Equal timestamps are ambiguous. Keep the existing conservative reset in that case.
    if !password
        && !s.skip_word
        && s.engine.word_len() > 0
        && s.word_started_at
            .is_some_and(|start| (start.wrapping_sub(time) as i32) > 0)
    {
        s.caret_id += 1;
        return;
    }
    lose_focus_word(s);
    s.skip_word = false;
}

/// The focused object reports itself as protected: a password field.
pub(super) unsafe fn is_protected(hwnd: HWND, object: i32, child: i32) -> bool {
    let mut acc: Option<IAccessible> = None;
    let mut var = OwnedVariant::default();
    unsafe {
        if AccessibleObjectFromEvent(hwnd, object as u32, child as u32, &mut acc, var.raw_mut())
            .is_err()
        {
            return false;
        }
        let Some(acc) = acc else { return false };
        acc.get_accState(var.raw())
            .is_ok_and(|state| OwnedVariant::from(state).is_protected())
    }
}
