use super::*;

impl Engine {
    /// Converts the keys typed of the word being typed, or of the last word, to the other layout.
    pub fn convert(&mut self, current: Option<Lang>) -> Option<Fix> {
        self.forget_fix();
        if self.buffer.len() > self.kept {
            let current = current?;
            let kept = self.kept;
            let strokes = std::mem::take(&mut self.buffer);
            self.reset();
            self.lost = None;
            return Some(Fix {
                erase: strokes.len() - kept,
                text: layout::text_for(&strokes[kept..], current.other()),
                switch_to: current.other(),
                retype_end: false,
            });
        }
        let last = self.last.take()?;
        if last.fixed.is_some() {
            self.last = Some(last);
            return self.undo();
        }
        let target = last.typed_in.other();
        let added = &last.strokes[last.kept..];
        let mut text = layout::text_for(added, target);
        if let Some((sign, shift)) = last.sign {
            text.push(sign.char_for(shift, target));
        }
        Some(Fix {
            erase: added.len() + 1,
            text,
            switch_to: target,
            retype_end: last.sign.is_none(),
        })
    }
}
