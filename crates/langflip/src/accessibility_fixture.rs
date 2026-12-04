//! Owned debug-only UI scenes, dispatched before settings, logging, hooks, updates or autostart.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow,
    WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW,
};
use windows::core::w;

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
        "enabled" | "paused" | "words" | "languages" => menu(scene, locale),
        _ => panic!("unknown accessibility fixture scene"),
    }
    true
}

struct Owner(HWND);
impl Drop for Owner {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

fn menu(scene: &str, locale: &str) {
    unsafe {
        let module = GetModuleHandleW(None).expect("fixture module");
        let owner = Owner(
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("Langflip accessibility fixture"),
                WS_OVERLAPPEDWINDOW,
                40,
                40,
                600,
                500,
                None,
                None,
                Some(module.into()),
                None,
            )
            .expect("owned menu window"),
        );
        let _ = ShowWindow(owner.0, SW_SHOWNORMAL);
        let _ = SetForegroundWindow(owner.0);
        let tray = crate::tray::Tray::new(scene != "paused", false);
        tray.set_language(Some(locale), &["workbench".into(), "songfactory".into()]);
        tray.accessibility_menu(owner.0.0 as isize, scene);
    }
}
