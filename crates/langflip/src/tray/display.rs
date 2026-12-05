use super::*;

impl Tray {
    /// Shows a change made in the settings file.
    pub fn set_enabled(&self, on: bool) {
        let on = on && self.blocked.borrow().is_none();
        self.enabled.set_checked(on);
        self.show(on, self.shown.get().1);
    }

    /// Shows the layout of the window in front. `None` stands for a layout other than these 2.
    pub fn set_lang(&self, lang: Option<Lang>) {
        self.show(self.shown.get().0, lang);
    }

    pub(super) fn show(&self, on: bool, lang: Option<Lang>) {
        if self.shown.replace((on, lang)) != (on, lang) {
            let _ = self.icon.set_icon(Some(icon(on, lang)));
            self.retip();
        }
    }

    /// Writes the tooltip for what the icon shows now, in the menu language.
    pub(super) fn retip(&self) {
        let (on, lang) = self.shown.get();
        if self.blocked.borrow().is_some() {
            let _ = self.icon.set_tooltip(Some(t!("status.blocked").as_ref()));
            return;
        }
        let _ = self
            .icon
            .set_tooltip(Some(tooltip(on, lang, &rust_i18n::locale())));
    }
}
