use super::*;
use windows::Win32::UI::WindowsAndMessaging::{GA_ROOT, GetAncestor};

pub(super) fn foreground_root(hwnd: HWND) -> Option<HWND> {
    let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
    (!root.is_invalid() && root == unsafe { GetForegroundWindow() }).then_some(root)
}

pub(super) fn foreground_changed() {
    with_state_if_available(|s| {
        sync_foreground(s);
        reload_settings(s);
    });
}

/// A key can reach the hook before the queued foreground notification.
pub(super) fn sync_foreground(s: &mut State) {
    update_foreground(s, unsafe { GetForegroundWindow() }, |hwnd| unsafe {
        let (app, elevated) = window_process(hwnd);
        WindowInfo {
            app,
            elevated,
            taskbar: is_taskbar(hwnd),
        }
    });
}

struct WindowInfo {
    app: Option<String>,
    elevated: bool,
    taskbar: bool,
}

fn update_foreground(s: &mut State, hwnd: HWND, inspect: impl FnOnce(HWND) -> WindowInfo) {
    if s.foreground == Some(hwnd) {
        return;
    }
    let WindowInfo {
        app,
        elevated,
        taskbar,
    } = inspect(hwnd);
    s.foreground = Some(hwnd);
    if !taskbar && !hwnd.is_invalid() {
        s.target = hwnd;
    }
    drop_word(s, "window");
    s.engine.forget_context();
    s.skip_word = false;
    s.password = false;
    s.last_focus = (0, 0, 0);
    s.expect = None;
    s.foreground_app = app;
    s.above = elevated && !s.self_elevated;
    refresh_window_exclusion(s);
    debug(format_args!(
        "front {hwnd:?} {:?}, elevated {elevated}, skip {}",
        s.foreground_app, s.skip_window
    ));
}

pub(super) fn refresh_window_exclusion(s: &mut State) {
    let app = s.foreground_app.as_deref();
    let excluded = app.is_some_and(|name| s.settings.is_excluded(name));
    // Words typed into the exceptions window go into the lists as typed.
    let own = app.is_some_and(|name| name.eq_ignore_ascii_case("langflip.exe"));
    s.skip_window =
        excluded || s.above || own || s.foreground.is_some_and(|hwnd| hwnd.is_invalid());
}

/// The taskbar and the tray overflow, which take the front on a click on the tray icon.
pub(super) unsafe fn is_taskbar(hwnd: HWND) -> bool {
    let mut buf = [0u16; 64];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
    matches!(
        String::from_utf16_lossy(&buf[..len]).as_str(),
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
    )
}

#[cfg(test)]
mod tests;
