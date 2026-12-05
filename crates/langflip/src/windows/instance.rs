use super::*;

pub(super) fn single_instance() -> Option<windows::core::Result<HANDLE>> {
    unsafe {
        // A second copy would fix each word twice. After an update the old copy
        // still holds the mutex for a moment, so the new one waits up to 10 seconds.
        let mut tries = if std::env::args().any(|a| a == "--updated") {
            50
        } else {
            0
        };
        let mutex = loop {
            let mutex = CreateMutexW(None, true, w!("Local\\Langflip"));
            if GetLastError() != ERROR_ALREADY_EXISTS {
                break mutex;
            }
            if tries == 0 {
                // A shortcut start opens the settings in the running copy. The autostart ones stay quiet.
                if crate::show::wanted(std::env::args()) {
                    let asked = crate::show::ask_running();
                    debug(format_args!(
                        "second start with --show, asked the running copy: {asked}"
                    ));
                }
                return None;
            }
            tries -= 1;
            if let Ok(handle) = mutex {
                let _ = CloseHandle(handle);
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        Some(mutex)
    }
}
