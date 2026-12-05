use super::*;

impl Tray {
    /// Lists the words Langflip keeps as typed. A click on one removes it.
    pub fn set_keep_words(&self, words: &[String]) {
        while self.keep_words.remove_at(0).is_some() {}
        self.keep_words
            .set_text(t!("menu.keepWords", count = words.len()));
        let hint = if words.is_empty() {
            t!("menu.keepWordsNone")
        } else {
            t!("menu.keepWordsHint")
        };
        let _ = self.keep_words.append(&self.edit);
        let _ = self.keep_words.append(&PredefinedMenuItem::separator());
        let _ = self.keep_words.append(&MenuItem::new(hint, false, None));
        for word in words {
            let item = MenuItem::with_id(format!("{KEEP_ID}{word}"), word, true, None);
            let _ = self.keep_words.append(&item);
        }
    }
}
