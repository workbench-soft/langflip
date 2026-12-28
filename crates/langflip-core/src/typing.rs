use super::*;

impl Engine {
    /// A letter key, before it goes through. Returns a fix when the word so far is in the wrong
    /// layout: the platform swallows the key, and the fix types it in the other layout.
    pub fn key(&mut self, stroke: Stroke, current: Option<Lang>) -> Option<Fix> {
        self.last = None;
        self.forget_fix();
        self.buffer.push(stroke);
        self.shown = match (self.shown.take(), current) {
            (Some(mut s), Some(lang)) => {
                s.push(layout::char_for(stroke, lang));
                Some(s)
            }
            _ => None,
        };
        // Letters typed onto a word already on screen stay as typed.
        if self.switched_from.is_some() || self.word_lang.is_some() {
            return None;
        }
        let current = current?;
        let text = decide::decide_prefix(&self.model, &self.buffer, current, &self.keep_words)?;
        self.shown = Some(text.clone());
        self.switched_from = Some(current);
        self.after_fix = true;
        Some(Fix {
            erase: self.buffer.len() - 1,
            text,
            switch_to: current.other(),
            retype_end: false,
        })
    }

    /// Backspace after Space resumes the last word.
    pub fn backspace(&mut self, after_space: bool) {
        self.reject();
        let last = self.last.take();
        if self.buffer.pop().is_none() {
            if let Some(last) = last.filter(|_| after_space) {
                self.go_on_with(last);
            }
            return;
        }
        if let Some(s) = self.shown.as_mut() {
            s.pop();
        }
        self.kept = self.kept.min(self.buffer.len());
        if self.buffer.len() == self.kept {
            self.switched_from = None;
            self.rejected = false;
        }
        if self.buffer.is_empty() {
            self.word_lang = None;
        }
    }

    /// Return whether the last key triggered a correction.
    pub fn reject(&mut self) -> bool {
        if !std::mem::take(&mut self.after_fix) {
            return false;
        }
        self.rejected = self.switched_from.is_some();
        true
    }

    /// The person went to another window: a Ctrl+Z there undoes something else.
    pub fn forget_fix(&mut self) {
        self.after_fix = false;
    }
}
