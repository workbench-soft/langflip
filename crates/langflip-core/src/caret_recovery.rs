use crate::{Engine, Lost};

const MAX_CARET_CHARS: usize = 40;

impl Engine {
    /// A different window cannot recover a word or undo a fix from the old one.
    pub fn forget_context(&mut self) {
        self.lost = None;
        self.forget_fix();
    }

    /// Keep a longer candidate across repeated focus events, without assuming they came
    /// from the same field. Only a matching caret read can restore it.
    pub fn reset_for_focus(&mut self) {
        let previous = self.lost.take();
        let empty = self.buffer.is_empty();
        self.reset();
        let Some(mut previous) = previous else { return };
        if empty {
            self.lost = Some(previous);
            return;
        }
        let Some(current) = self.lost.as_mut() else {
            return;
        };
        if !fresh(&previous) || !fresh(current) {
            return;
        }
        let mut prefix = previous.longer.take().map_or(previous, |longer| *longer);
        if prefix.buffer.len() + current.buffer.len() > MAX_CARET_CHARS {
            return;
        }
        prefix.buffer.extend_from_slice(&current.buffer);
        prefix.shown.push_str(&current.shown);
        current.longer = Some(Box::new(prefix));
    }

    /// A quick read can confirm tracked text without adopting an unrelated word.
    pub fn restore_focus_word(&mut self, before_caret: &str) -> bool {
        let fresh = self.word_lang.is_none() && self.switched_from.is_none();
        let Some(added) = self.shown.as_deref().filter(|_| fresh) else {
            return false;
        };
        let Some(mut lost) = self.lost.take() else {
            return false;
        };
        if lost
            .longer
            .as_ref()
            .is_some_and(|longer| confirms(longer, before_caret, added))
        {
            lost = *lost.longer.take().unwrap();
        } else if !confirms(&lost, before_caret, added) {
            self.lost = Some(lost);
            return false;
        }
        let mut buffer = lost.buffer;
        buffer.append(&mut self.buffer);
        self.buffer = buffer;
        self.kept = lost.kept;
        self.word_lang = lost.word_lang;
        self.switched_from = lost.switched_from;
        self.shown = Some(lost.shown + added);
        true
    }

    pub(super) fn finish_caret_recovery(&mut self, before_caret: &str) -> bool {
        let restored = self.restore_focus_word(before_caret);
        self.lost = None;
        restored
    }
}

fn confirms(lost: &Lost, before_caret: &str, added: &str) -> bool {
    if !added.is_empty() && (lost.switched_from.is_some() || lost.word_lang.is_some()) {
        return false;
    }
    // The app may not have received all the tracked keys by the time the worker reads.
    added
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(added.len()))
        .any(|end| {
            before_caret
                .strip_suffix(&added[..end])
                .and_then(|t| t.strip_suffix(&lost.shown))
                .is_some_and(|rest| !rest.chars().last().is_some_and(char::is_alphanumeric))
        })
}

fn fresh(lost: &Lost) -> bool {
    lost.kept == 0 && lost.word_lang.is_none() && lost.switched_from.is_none()
}
