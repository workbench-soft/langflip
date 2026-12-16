use super::*;
use crate::caret::Reading;

pub(in super::super) fn go_on_with_caret_word() {
    with_state_if_available(apply_ready_caret);
}

/// A ready result can precede its posted wake-up message in the Windows queue.
pub(in super::super) fn apply_ready_caret(s: &mut State) {
    if let Some((id, reading)) = s.caret.take() {
        match reading {
            Reading::Early(text) => {
                if current(s, id) && s.engine.restore_focus_word(&text) {
                    s.caret_id += 1;
                    s.word_started_at = None;
                }
            }
            Reading::Settled(text) => apply_caret_word(s, id, &text),
        }
    }
}

pub(in super::super) fn apply_caret_word(s: &mut State, id: u64, text: &str) {
    if current(s, id) {
        let word = s.engine.continue_word(text);
        if word.is_some() {
            s.word_started_at = None;
        }
        debug(format_args!("word before the caret: {word:?}"));
    }
}

fn current(s: &State, id: u64) -> bool {
    id == s.caret_id && s.settings.enabled && !s.skip_window && !s.password && !s.skip_word
}
