use super::*;

mod caret_results;
#[cfg(test)]
pub(super) use caret_results::apply_caret_word;
pub(super) use caret_results::{apply_ready_caret, go_on_with_caret_word};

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
    request_caret(s, false);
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
    request_caret(s, !s.skip_word && keys > 0);
}

fn request_caret(s: &State, confirm_early: bool) {
    if s.settings.enabled && !s.skip_window && !s.password {
        s.caret.request(s.caret_id, confirm_early);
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
