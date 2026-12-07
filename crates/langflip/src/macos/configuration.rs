use super::*;

pub(super) fn reload_settings(s: &mut State) {
    if !s.settings.reload() {
        return;
    }
    s.engine.keep_words = s.settings.keep_set();
    s.engine.fix_words = s.settings.fix_set();
    show_problem(s);
    show_language(s);
}

/// Sets the menu language from the settings and relabels the tray menu in it.
pub(super) fn show_language(s: &State) {
    language::apply(s.settings.language.as_deref());
    if let Some(tray) = &s.tray {
        tray.set_language(s.settings.language.as_deref(), &s.settings.keep_words);
    }
}

/// Saves the word lists once the engine changed them: Undo, Backspace or Ctrl+Z after a fix,
/// Shift+Pause on a short word.
pub(super) fn save_lists(s: &mut State) {
    if s.engine.take_lists_changed() {
        s.settings
            .store_lists(&s.engine.keep_words, &s.engine.fix_words);
        show_keep_words(s);
        show_problem(s);
    }
}

/// Shows the words Langflip keeps in the tray menu.
pub(super) fn show_keep_words(s: &State) {
    if let Some(tray) = &s.tray {
        tray.set_keep_words(&s.settings.keep_words);
    }
}
