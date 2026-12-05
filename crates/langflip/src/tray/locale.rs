use super::*;

impl Tray {
    /// Checks the chosen language and relabels the menu in the language now set.
    pub fn set_language(&self, choice: Option<&str>, keep_words: &[String]) {
        let chosen = format!("{LANG_ID}{}", language::chosen(choice).unwrap_or_default());
        for item in &self.languages {
            item.set_checked(item.id().as_ref() == chosen);
        }
        self.enabled.set_text(t!("menu.fix"));
        self.autostart.set_text(t!("menu.autostart"));
        self.language.set_text(t!("menu.language"));
        self.languages[0].set_text(t!("menu.languageSystem"));
        self.edit.set_text(t!("menu.keepWordsEdit"));
        self.open.set_text(t!("menu.settings"));
        self.quit.set_text(t!("menu.quit"));
        self.problem.set_text(if self.blocked.borrow().is_some() {
            t!("status.blocked")
        } else {
            t!("status.ready")
        });
        self.retip();
        self.set_keep_words(keep_words);
    }
}
