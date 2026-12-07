use super::*;

impl Tray {
    /// The menu shows its checks and words once [`Tray::set_language`] runs.
    pub fn new(enabled: bool, autostart: bool) -> Tray {
        let enabled_item = CheckMenuItem::new(t!("menu.fix"), true, enabled, None);
        let autostart_item = CheckMenuItem::new(t!("menu.autostart"), true, autostart, None);
        let keep_words = Submenu::new(t!("menu.keepWords", count = 0), true);
        let language_menu = Submenu::new(t!("menu.language"), true);
        let system = ("", t!("menu.languageSystem").into_owned());
        let rows = LANGUAGES.map(|(code, name)| (code, name.to_owned()));
        let languages: Vec<CheckMenuItem> = std::iter::once(system)
            .chain(rows)
            .map(|(code, name)| {
                CheckMenuItem::with_id(format!("{LANG_ID}{code}"), name, true, false, None)
            })
            .collect();
        let _ = language_menu.append(&languages[0]);
        let _ = language_menu.append(&PredefinedMenuItem::separator());
        for item in &languages[1..] {
            let _ = language_menu.append(item);
        }
        let edit = MenuItem::new(t!("menu.keepWordsEdit"), true, None);
        let open = MenuItem::new(t!("menu.settings"), true, None);
        let quit = MenuItem::new(t!("menu.quit"), true, None);
        let problem = MenuItem::new(t!("status.ready"), false, None);
        let menu = Menu::new();
        let _ = menu.append(&problem);
        let _ = menu.append(&enabled_item);
        let _ = menu.append(&autostart_item);
        let _ = menu.append(&keep_words);
        let _ = menu.append(&language_menu);
        let _ = menu.append(&open);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit);
        #[cfg(all(windows, debug_assertions))]
        let fixture_menu = menu.clone();
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            // The left click pauses fixing, the double click switches the layout,
            // the right click opens the menu.
            .with_menu_on_left_click(false)
            .with_tooltip(tooltip(enabled, None, &rust_i18n::locale()))
            .with_icon(icon(enabled, None))
            .build()
            .expect("the tray icon could not be created");
        Tray {
            #[cfg(all(windows, debug_assertions))]
            fixture_menu,
            icon,
            enabled: enabled_item,
            problem,
            blocked: RefCell::new(None),
            autostart: autostart_item,
            keep_words,
            edit,
            language: language_menu,
            languages,
            open,
            quit,
            shown: Cell::new((enabled, None)),
            click: Cell::new(None),
        }
    }
}
