use super::*;

pub fn run(engine: Engine, settings: Settings, first_start: bool) {
    unsafe {
        let Some(_mutex) = single_instance() else {
            return;
        };
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        // Autostart turns on by itself after install. Later starts keep the person's choice,
        // and rewrite the path in case langflip.exe moved.
        let autostart = first_start || autostart::enabled();
        if autostart {
            // schtasks.exe takes 40 to 150 ms, and the keys typed meanwhile would get no fix.
            AUTOSTART.set(Some(std::thread::spawn(|| autostart::set(true))));
        }
        crate::theme::follow_system();
        let tray = Tray::new(settings.enabled, autostart);
        tray.set_problem(settings.issue.as_deref());
        tray.set_language(settings.language.as_deref(), &settings.keep_words);
        STATE.with(|s| *s.borrow_mut() = Some(State::new(engine, settings, Some(tray))));

        let _kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0)
            .expect("the keyboard hook could not be set");
        let _mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), None, 0)
            .expect("the mouse hook could not be set");
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let _fg = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(win_event),
            0,
            0,
            flags,
        );
        let _focus = SetWinEventHook(
            EVENT_OBJECT_FOCUS,
            EVENT_OBJECT_FOCUS,
            None,
            Some(win_event),
            0,
            0,
            flags,
        );
        foreground_changed();
        if first_start {
            crate::welcome::show();
        }
        crate::update::start(GetCurrentThreadId());
        crate::show::listen(GetCurrentThreadId(), WM_APP_SHOW);
        wake_poll();

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            match msg.message {
                WM_APP_FIX => apply_queued_fix(),
                WM_APP_REPLAY => replay_held(),
                WM_TIMER if msg.wParam.0 == REPLAY_TIMER.get() => replay_held(),
                WM_APP_CARET => go_on_with_caret_word(),
                WM_APP_LISTS => take_lists(),
                WM_APP_SHOW => {
                    debug(format_args!("a shortcut start asked for the settings"));
                    open_settings();
                }
                WM_TIMER
                    if with_state(|s| s.switch.as_ref().map(|w| w.timer)).flatten()
                        == Some(msg.wParam.0) =>
                {
                    finish_switch()
                }
                WM_TIMER if msg.wParam.0 == POLL_TIMER.get() => poll_tick(),
                _ => {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            handle_tray();
        }
    }
}
