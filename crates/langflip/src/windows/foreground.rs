use super::*;

pub(super) fn foreground_changed() {
    let (app, elevated) = unsafe { foreground_process() };
    let hwnd = unsafe { GetForegroundWindow() };
    let taskbar = unsafe { is_taskbar(hwnd) };
    with_state(|s| {
        if !taskbar && !hwnd.is_invalid() {
            s.target = hwnd;
        }
        reload_settings(s);
        drop_word(s, "window");
        s.engine.forget_fix();
        s.skip_word = false;
        s.password = false;
        let excluded = app.as_deref().is_some_and(|a| s.settings.is_excluded(a));
        s.above = elevated && !s.self_elevated;
        // Words typed into the exceptions window go into the lists as typed.
        let own = app
            .as_deref()
            .is_some_and(|a| a.eq_ignore_ascii_case("langflip.exe"));
        s.skip_window = excluded || s.above || own;
        debug(format_args!(
            "front {hwnd:?} {app:?}, elevated {elevated}, skip {}",
            s.skip_window
        ));
    });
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
