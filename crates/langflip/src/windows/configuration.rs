use super::*;

/// Picks up an edit of the settings file made by hand.
pub(super) fn reload_settings(s: &mut State) {
    if !s.settings.reload() {
        return;
    }
    refresh_window_exclusion(s);
    s.engine.keep_words = s.settings.keep_set();
    s.engine.fix_words = s.settings.fix_set();
    if let Some(tray) = &s.tray {
        tray.set_problem(s.settings.issue.as_deref());
        tray.set_enabled(s.settings.enabled);
    }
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
/// The exceptions window saved: both lists go to the file and the engine.
pub(super) fn take_lists() {
    with_state(|s| {
        while let Ok((keep, fix)) = s.lists.1.try_recv() {
            debug(format_args!(
                "exceptions saved: {} keep, {} fix",
                keep.len(),
                fix.len()
            ));
            s.settings.keep_words = keep;
            s.settings.fix_words = fix;
            s.settings.save();
            show_problem(s);
            s.engine.keep_words = s.settings.keep_set();
            s.engine.fix_words = s.settings.fix_set();
            show_keep_words(s);
        }
    });
}

pub(super) fn show_keep_words(s: &State) {
    if let Some(tray) = &s.tray {
        tray.set_keep_words(&s.settings.keep_words);
    }
}

pub(super) fn show_problem(s: &State) {
    if let Some(tray) = &s.tray {
        tray.set_problem(s.settings.issue.as_deref());
        tray.set_enabled(s.settings.enabled);
    }
}

pub(super) fn open_settings() {
    if let Err(error) = crate::settings_ui::open() {
        with_state(|s| s.tray.as_ref().map(|tray| tray.set_problem(Some(&error))));
    }
}
