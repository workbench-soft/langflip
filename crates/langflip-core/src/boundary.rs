use super::*;

impl Engine {
    /// A sign key such as `?` or `-` finished the word. Returns the fix to apply in place of the
    /// key: the fix types the sign as the other layout gives it.
    pub fn sign(&mut self, sign: Sign, shift: bool, current: Option<Lang>) -> Option<Fix> {
        let mut fix = self.end_word(current);
        if let Some(last) = self.last.as_mut() {
            last.sign = Some((sign, shift));
        }
        if let Some(fix) = fix.as_mut() {
            fix.text.push(sign.char_for(shift, fix.switch_to));
        }
        fix
    }

    /// An end key finished the word. Returns the fix to apply before the end key goes through.
    pub fn end_word(&mut self, current: Option<Lang>) -> Option<Fix> {
        let strokes = std::mem::take(&mut self.buffer);
        let kept = std::mem::take(&mut self.kept);
        let word_lang = self.word_lang.take();
        let switched_from = self.switched_from.take();
        self.rejected = false;
        self.last = None;
        self.lost = None;
        self.shown = Some(String::new());
        self.forget_fix();
        // A second Space ends no word, and the word before it stays out of reach.
        if strokes.is_empty() {
            return None;
        }
        let current = current?;
        if let Some(typed_in) = switched_from {
            // Switched while typed: a second decision could flip it back.
            let fixed = Some(layout::text_for(&strokes[kept..], typed_in.other()));
            self.last = Some(LastWord {
                strokes,
                kept,
                typed_in,
                fixed,
                shown_in: Some(typed_in.other()),
                sign: None,
            });
            return None;
        }
        let (text, shown_in) = match word_lang {
            // Letters typed onto a word already on screen stay as typed.
            Some(lang) => (
                None,
                (current == lang || kept == strokes.len()).then_some(lang),
            ),
            None => {
                let lists = (&self.keep_words, &self.fix_words);
                match decide::decide_with(&self.model, &strokes, current, lists, decide::THRESHOLD)
                {
                    Some(c) => {
                        let whole = c.convert == strokes.len();
                        (Some(c.text), whole.then_some(current.other()))
                    }
                    None => (None, Some(current)),
                }
            }
        };
        let fix = text.map(|text| Fix {
            erase: strokes.len(),
            text,
            switch_to: current.other(),
            retype_end: false,
        });
        let fixed = fix.as_ref().map(|f| f.text.clone());
        self.after_fix = fixed.is_some();
        self.last = Some(LastWord {
            strokes,
            kept,
            typed_in: current,
            fixed,
            shown_in,
            sign: None,
        });
        fix
    }
}
