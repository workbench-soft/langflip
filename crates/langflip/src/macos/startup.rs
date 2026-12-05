use super::*;

pub fn run(engine: Engine, settings: Settings, first_start: bool) {
    let mtm = MainThreadMarker::new().expect("Langflip starts on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    if first_start {
        ask_for_access();
    }

    // Autostart turns on by itself after install. Later starts keep the person's choice,
    // and rewrite the path in case the binary moved.
    let autostart = first_start || launch_agent().exists();
    if autostart {
        set_autostart(true);
    }
    let tray = Tray::new(settings.enabled, autostart);
    tray.set_problem(settings.issue.as_deref());
    tray.set_language(settings.language.as_deref(), &settings.keep_words);
    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            engine,
            settings,
            front_pid: 0,
            skip_app: false,
            pending: false,
            held: Vec::new(),
            last_end_key: KeyCode::SPACE,
            tray: Some(tray),
            tap: None,
        })
    });

    refresh_access();

    // The tray menu has no run loop hook of its own here, so a timer reads its clicks and the layout.
    let timer = CFRunLoopTimer::new(0.0, 0.2, 0, 0, poll_tray, std::ptr::null_mut());
    CFRunLoop::get_current().add_timer(&timer, unsafe { kCFRunLoopCommonModes });
    app.run();
}
