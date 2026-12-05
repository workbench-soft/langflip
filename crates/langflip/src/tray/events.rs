use super::*;

impl Tray {
    /// The next click on the icon or the menu, if one is waiting.
    pub fn poll(&self) -> Option<Action> {
        if self
            .click
            .get()
            .is_some_and(|t| t.elapsed() >= DOUBLE_CLICK)
        {
            self.click.set(None);
            if self.blocked.borrow().is_some() {
                return Some(Action::OpenSettings);
            }
            let on = !self.enabled.is_checked();
            self.set_enabled(on);
            return Some(Action::Enable(on));
        }
        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                // Both systems report each click, so 2 in a row make the double click.
                if self.click.take().is_some() {
                    return Some(Action::SwitchLayout);
                }
                self.click.set(Some(Instant::now()));
            }
        }
        let event = MenuEvent::receiver().try_recv().ok()?;
        let id = event.id();
        if id == self.problem.id() {
            Some(Action::OpenSettings)
        } else if id == self.enabled.id() {
            let on = self.enabled.is_checked();
            self.set_enabled(on);
            Some(Action::Enable(on))
        } else if id == self.autostart.id() {
            Some(Action::Autostart(self.autostart.is_checked()))
        } else if let Some(word) = id.as_ref().strip_prefix(KEEP_ID) {
            Some(Action::RemoveKeepWord(word.to_owned()))
        } else if let Some(code) = id.as_ref().strip_prefix(LANG_ID) {
            Some(Action::SetLanguage(
                (!code.is_empty()).then(|| code.to_owned()),
            ))
        } else if id == self.edit.id() {
            Some(Action::EditExceptions)
        } else if id == self.open.id() {
            Some(Action::OpenSettings)
        } else if id == self.quit.id() {
            Some(Action::Quit)
        } else {
            None
        }
    }
}
