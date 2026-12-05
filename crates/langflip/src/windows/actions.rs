use super::*;

pub(super) fn handle_tray() {
    let Some(action) = with_state(|s| s.tray.as_ref().and_then(Tray::poll)).flatten() else {
        return;
    };
    match action {
        Action::Enable(on) => {
            with_state(|s| {
                s.settings.enabled = on;
                s.settings.save();
                show_problem(s);
                s.engine.reset();
            });
        }
        Action::SwitchLayout => {
            let Some(target) = target() else { return };
            let to = window_lang(target).map_or(Lang::En, Lang::other);
            unsafe {
                // The click brought the taskbar to the front, so the window gets it back.
                let _ = SetForegroundWindow(target);
            }
            with_state(|s| {
                if let Some(old) = s.switch.take() {
                    let _ = unsafe { KillTimer(None, old.timer) };
                }
                let timer = unsafe { SetTimer(None, 0, SWITCH_TICK_MS, None) };
                s.switch = Some(Switch {
                    window: target,
                    to,
                    timer,
                    ticks: 0,
                });
                s.tray.as_ref().map(|t| t.set_lang(Some(to)))
            });
        }
        Action::Autostart(on) => {
            // A toggle during the rewrite at start would race it in schtasks.exe.
            if let Some(start) = AUTOSTART.take() {
                let _ = start.join();
            }
            autostart::set(on);
        }
        Action::RemoveKeepWord(word) => {
            with_state(|s| {
                s.settings.remove_keep_word(&word);
                s.engine.keep_words = s.settings.keep_set();
                s.engine.fix_words = s.settings.fix_set();
                show_keep_words(s);
                show_problem(s);
            });
        }
        Action::SetLanguage(choice) => {
            with_state(|s| {
                s.settings.language = choice;
                s.settings.save();
                show_problem(s);
                show_language(s);
            });
        }
        Action::EditExceptions => {
            with_state(|s| {
                let (keep, fix) = (&s.settings.keep_words, &s.settings.fix_words);
                let done = s.lists.0.clone();
                let thread = unsafe { GetCurrentThreadId() };
                crate::exceptions::open(keep, fix, done, thread, WM_APP_LISTS);
            });
        }
        Action::OpenSettings => open_settings(),
        Action::Quit => unsafe { PostQuitMessage(0) },
    }
}
