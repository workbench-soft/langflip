//! Owned debug-only UI scenes, dispatched before settings, logging, hooks, updates or autostart.

pub(crate) fn run() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.iter().any(|arg| arg == "--accessibility-fixture") {
        return false;
    }
    let [flag, scene, locale] = args.as_slice() else {
        panic!("accessibility fixture requires exactly scene and locale");
    };
    assert_eq!(flag, "--accessibility-fixture");
    assert!(
        crate::language::LANGUAGES
            .iter()
            .any(|(code, _)| code == locale)
    );
    crate::language::apply(Some(locale));
    crate::theme::follow_system();
    match scene.as_str() {
        "exceptions-empty" => crate::exceptions::accessibility_fixture(false),
        "exceptions-populated" => crate::exceptions::accessibility_fixture(true),
        "welcome" => crate::welcome::message(),
        "update" => {
            crate::update::prompt("2099.12.31.1", 5_903_360);
        }
        "update-failed" => crate::update::failed(),
        "update-restart" => crate::update::restart_notice("2099.12.31.1"),
        "enabled" | "paused" | "words" | "languages" => menu(scene, locale),
        _ => panic!("unknown accessibility fixture scene"),
    }
    true
}

fn menu(scene: &str, locale: &str) {
    let tray = crate::tray::Tray::new(scene != "paused", false);
    tray.set_language(Some(locale), &["workbench".into(), "songfactory".into()]);
    unsafe {
        tray.accessibility_menu(scene);
    }
}
