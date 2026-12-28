use super::Settings;
use std::collections::HashSet;

impl Settings {
    pub fn keep_set(&self) -> HashSet<String> {
        self.keep_words.iter().map(|w| w.to_lowercase()).collect()
    }

    pub fn fix_set(&self) -> HashSet<String> {
        self.fix_words.iter().map(|w| w.to_lowercase()).collect()
    }

    pub fn is_excluded(&self, app: &str) -> bool {
        self.excluded_apps
            .iter()
            .any(|a| a.eq_ignore_ascii_case(app))
    }

    /// Lets Langflip fix the word again: the person removed it in the tray menu.
    pub fn remove_keep_word(&mut self, word: &str) {
        let word = word.to_lowercase();
        self.keep_words.retain(|w| w.to_lowercase() != word);
        self.save();
    }
}
