use crate::{Engine, Fix, layout};

#[cfg(test)]
mod tests;

impl Fix {
    /// Enter may have sent the message and Tab moved the focus, so after them only the layout switches.
    pub fn for_end_key(self, space: bool) -> Fix {
        if space || !self.retype_end {
            return self;
        }
        Fix {
            erase: 0,
            text: String::new(),
            retype_end: false,
            ..self
        }
    }
}

impl Engine {
    /// Restore an automatic fix before or after the word ends.
    pub fn undo(&mut self) -> Option<Fix> {
        self.forget_fix();
        if self.switched_from.is_some() {
            return self.undo_current();
        }
        let last = self.last.take()?;
        let fixed = last.fixed?;
        let typed = layout::text_for(&last.strokes[last.kept..], last.typed_in);
        // A sign went in place of the end key: it goes back as the person typed it.
        let (text, retype_end) = match last.sign {
            Some((sign, shift)) => (
                typed + &sign.char_for(shift, last.typed_in).to_string(),
                false,
            ),
            None => (typed, true),
        };
        Some(Fix {
            erase: fixed.chars().count() + 1,
            text,
            switch_to: last.typed_in,
            retype_end,
        })
    }

    fn undo_current(&mut self) -> Option<Fix> {
        let typed_in = self.switched_from?;
        let fixed = layout::text_for(&self.buffer, typed_in.other());
        if self.kept != 0
            || self.rejected
            || fixed.is_empty()
            || self.shown.as_deref() != Some(fixed.as_str())
        {
            return None;
        }
        let typed = layout::text_for(&self.buffer, typed_in);
        self.switched_from = None;
        self.word_lang = Some(typed_in);
        self.shown = Some(typed.clone());
        self.lost = None;
        Some(Fix {
            erase: fixed.chars().count(),
            text: typed,
            switch_to: typed_in,
            retype_end: false,
        })
    }
}
