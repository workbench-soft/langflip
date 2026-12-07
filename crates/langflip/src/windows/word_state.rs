use super::*;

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

/// Drops the word being typed, and logs why when it had keys.
pub(super) fn drop_word(s: &mut State, why: &str) {
    let keys = s.engine.word_len();
    if keys > 0 {
        debug(format_args!("drop a word of {keys} keys: {why}"));
    }
    s.engine.reset();
}

/// The caret moved, or a sign or a shortcut ended the word. The app then tells which word, if
/// any, sits before the caret.
pub(super) fn lose_word(s: &mut State, why: &str) {
    drop_word(s, why);
    if s.settings.enabled && !s.skip_window && !s.password {
        s.caret_id += 1;
        s.caret.request(s.caret_id);
    }
}

/// The text before the caret arrived. The word it ends with is the start of the next keys.
pub(super) fn go_on_with_caret_word() {
    with_state(|s| {
        let Some((id, text)) = s.caret.take() else {
            return;
        };
        if id == s.caret_id {
            // The log keeps the size and the layout, not the word.
            let word = s.engine.continue_word(&text);
            debug(format_args!("word before the caret: {word:?}"));
        }
    });
}
