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

    pub(super) fn restore_lost(&mut self, before_caret: &str) -> bool {
        let Some(mut lost) = self.lost.take() else {
            return false;
        };
        if let Some(longer) = lost.longer.take()
            && self.restore_candidate(*longer, before_caret)
        {
            return true;
        }
        self.restore_candidate(lost, before_caret)
    }

    fn restore_candidate(&mut self, lost: Lost, before_caret: &str) -> bool {
        let fresh = self.word_lang.is_none() && self.switched_from.is_none();
        let Some(added) = self.shown.as_deref().filter(|_| fresh) else {
            return false;
        };
        if !added.is_empty() && (lost.switched_from.is_some() || lost.word_lang.is_some()) {
            return false;
        }
        // A worker may have read the caret before some of the tracked keys reached the app.
        // Match the exact lost word plus any observed prefix of the new tracked characters.
        let matches = added
            .char_indices()
            .map(|(i, _)| i)
            .chain(std::iter::once(added.len()))
            .any(|end| {
                before_caret
                    .strip_suffix(&added[..end])
                    .and_then(|t| t.strip_suffix(&lost.shown))
                    .is_some_and(|rest| !rest.chars().last().is_some_and(char::is_alphanumeric))
            });
        if !matches {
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
}

fn fresh(lost: &Lost) -> bool {
    lost.kept == 0 && lost.word_lang.is_none() && lost.switched_from.is_none()
}
