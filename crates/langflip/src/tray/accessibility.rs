use super::Tray;

impl Tray {
    /// Opens the production menu on its actual tray window, without hooks or settings.
    pub(crate) unsafe fn accessibility_menu(&self, scene: &str) {
        use tray_icon::menu::ContextMenu;
        let hwnd = self.icon.window_handle() as isize;
        let position = Some(tray_icon::menu::dpi::PhysicalPosition::new(100, 100).into());
        unsafe {
            match scene {
                "words" => self.keep_words.show_context_menu_for_hwnd(hwnd, position),
                "languages" => self.language.show_context_menu_for_hwnd(hwnd, position),
                _ => self.fixture_menu.show_context_menu_for_hwnd(hwnd, position),
            };
        }
    }
}
