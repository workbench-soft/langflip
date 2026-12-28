use super::*;

impl Engine {
    pub(super) fn go_on_with(&mut self, last: LastWord) {
        let Some(lang) = last.shown_in.filter(|_| last.sign.is_none()) else {
            return;
        };
        self.shown = Some(layout::text_for(&last.strokes, lang));
        self.kept = last.strokes.len();
        self.buffer = last.strokes;
        self.word_lang = Some(lang);
    }

    /// The text before the caret, read from the app after the caret moved. Its last word becomes
    /// the start of the word being typed. Returns the number of its keys and its layout.
    pub fn continue_word(&mut self, before_caret: &str) -> Option<(usize, Lang)> {
        if self.finish_caret_recovery(before_caret) {
            return Some((self.buffer.len(), self.word_lang.unwrap_or(Lang::En)));
        }
        if !self.buffer.is_empty() {
            return None;
        }
        let (strokes, lang) = layout::word_before(before_caret)?;
        self.shown = Some(layout::text_for(&strokes, lang));
        self.kept = strokes.len();
        self.buffer = strokes;
        self.word_lang = Some(lang);
        Some((self.kept, lang))
    }

    /// How many keys the word being typed has.
    pub fn word_len(&self) -> usize {
        self.buffer.len()
    }

    /// The caret moved, the window changed or a shortcut ran: the word is gone.
    pub fn reset(&mut self) {
        let strokes = std::mem::take(&mut self.buffer);
        self.rejected = false;
        let shown = self.shown.replace(String::new());
        if let Some(shown) = shown.filter(|_| !strokes.is_empty()) {
            self.lost = Some(Lost {
                buffer: strokes,
                kept: self.kept,
                word_lang: self.word_lang,
                switched_from: self.switched_from,
                shown,
                longer: None,
            });
        }
        // A focus change can come between a fix and its Ctrl+Z, so the mark of the fix stays.
        self.last = None;
        self.kept = 0;
        self.word_lang = None;
        self.switched_from = None;
    }
}
