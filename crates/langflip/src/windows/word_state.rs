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
    s.caret_id += 1;
    s.word_started_at = None;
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
    request_caret(s);
}

/// Focus notifications may interrupt a single editor repeatedly while it is being created.
pub(super) fn lose_focus_word(s: &mut State) {
    s.caret_id += 1;
    s.word_started_at = None;
    let keys = s.engine.word_len();
    if keys > 0 {
        debug(format_args!("drop a word of {keys} keys: focus"));
    }
    if s.password || s.skip_window || !s.settings.enabled || s.skip_word {
        s.engine.reset();
    } else {
        s.engine.reset_for_focus();
    }
    request_caret(s);
}

fn request_caret(s: &State) {
    if s.settings.enabled && !s.skip_window && !s.password {
        s.caret.request(s.caret_id);
    }
}

/// The text before the caret arrived. The word it ends with is the start of the next keys.
pub(super) fn go_on_with_caret_word() {
    with_state_if_available(apply_ready_caret);
}

/// A ready result can precede its posted wake-up message in the Windows queue.
pub(super) fn apply_ready_caret(s: &mut State) {
    if let Some((id, text)) = s.caret.take() {
        apply_caret_word(s, id, &text);
    }
}

/// Track only the start of a fresh word, not text restored from the caret.
pub(super) fn track_stroke(
    s: &mut State,
    stroke: Stroke,
    lang: Option<Lang>,
    time: u32,
) -> Option<Fix> {
    if s.engine.word_len() == 0 {
        s.word_started_at = Some(time);
    }
    s.engine.key(stroke, lang)
}

/// A word boundary or window change invalidates any outstanding caret read.
pub(super) fn end_caret_read(s: &mut State, vk: VIRTUAL_KEY) {
    s.caret_id += 1;
    s.last_end_vk = vk;
    s.word_started_at = None;
}

/// Only a read from the current input context can restore a word.
pub(super) fn apply_caret_word(s: &mut State, id: u64, text: &str) {
    if id == s.caret_id && s.settings.enabled && !s.skip_window && !s.password && !s.skip_word {
        let word = s.engine.continue_word(text);
        if word.is_some() {
            s.word_started_at = None;
        }
        debug(format_args!("word before the caret: {word:?}"));
    }
}
