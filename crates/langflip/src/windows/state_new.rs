use super::*;

impl State {
    pub(super) fn new(engine: Engine, settings: Settings, tray: Option<Tray>) -> State {
        let main_thread = unsafe { GetCurrentThreadId() };
        State {
            engine,
            settings,
            caret: Caret::start(main_thread, WM_APP_CARET),
            caret_id: 0,
            lists: channel(),
            self_elevated: process_elevated(unsafe { GetCurrentProcess() }),
            skip_window: false,
            above: false,
            password: false,
            skip_word: false,
            expect: None,
            queued: None,
            last_end_vk: VK_SPACE,
            last_focus: (0, 0, 0),
            word_started_at: None,
            foreground: None,
            foreground_app: None,
            target: HWND::default(),
            switch: None,
            tray,
        }
    }
}
