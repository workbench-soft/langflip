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

/// Shows the words Langflip keeps in the tray menu.
pub(super) fn show_keep_words(s: &State) {
    if let Some(tray) = &s.tray {
        tray.set_keep_words(&s.settings.keep_words);
    }
}
