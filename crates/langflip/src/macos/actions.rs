use super::*;

pub(super) extern "C" fn poll_tray(_timer: CFRunLoopTimerRef, _info: *mut c_void) {
    refresh_access();
    with_state(|s| {
        show_problem(s);
        s.tray.as_ref().map(|t| t.set_lang(current_lang()))
    });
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
            let to = current_lang().map_or(Lang::En, Lang::other);
            switch_layout(to);
            with_state(|s| s.tray.as_ref().map(|t| t.set_lang(Some(to))));
        }
        Action::Autostart(on) => set_autostart(on),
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
        Action::EditExceptions | Action::OpenSettings => {
            if let Err(error) = crate::settings_ui::open() {
                with_state(|s| s.tray.as_ref().map(|tray| tray.set_problem(Some(&error))));
            }
        }
        Action::Quit => std::process::exit(0),
    }
}
