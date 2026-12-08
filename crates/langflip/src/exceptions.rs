//! Windows: a window to edit both word lists, a word per line, on a thread of its own.
//!
//! A modal loop on the main thread would drop the messages the hooks post there.

mod controls;
mod font;
mod message;
mod window;

use std::cell::RefCell;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::mpsc::Sender;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;

use window::run;

/// The lists as the person saved them: words to leave as typed, then words to fix.
pub type Lists = (Vec<String>, Vec<String>);

/// The open window, so a second click brings it to the front.
static OPEN: AtomicIsize = AtomicIsize::new(0);
const ID_SAVE: i32 = 1;
const ID_CANCEL: i32 = 2;

struct Window {
    keep: HWND,
    fix: HWND,
    done: Sender<Lists>,
    main_thread: u32,
    wake: u32,
}

thread_local! {
    static WINDOW: RefCell<Option<Window>> = const { RefCell::new(None) };
}

/// The words of a list: split on spaces and lines, lowercase, sorted, each once.
pub fn words(text: &str) -> Vec<String> {
    let mut list: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    list.sort();
    list.dedup();
    list
}

/// Opens the window. Save sends the lists to `done` and posts `wake` to the main thread.
pub fn open(keep: &[String], fix: &[String], done: Sender<Lists>, main_thread: u32, wake: u32) {
    let open = OPEN.load(Ordering::Acquire);
    if open != 0 {
        let _ = unsafe { SetForegroundWindow(HWND(open as *mut _)) };
        return;
    }
    let (keep, fix) = (keep.join("\r\n"), fix.join("\r\n"));
    std::thread::spawn(move || unsafe { run(&keep, &fix, done, main_thread, wake) });
}

/// The actual editor, with only in-memory data, on the isolated debug fixture's UI thread.
#[cfg(debug_assertions)]
pub(crate) fn accessibility_fixture(populated: bool) {
    let (done, _received) = std::sync::mpsc::channel();
    let (keep, fix) = if populated {
        ("workbench\r\nsongfactory", "ghbdtn")
    } else {
        ("", "")
    };
    unsafe {
        run(
            keep,
            fix,
            done,
            windows::Win32::System::Threading::GetCurrentThreadId(),
            WM_APP + 1,
        )
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_pasted_list_becomes_words() {
        let list = super::words("Ghbdtn\r\nghbdtn  hf,jnf\n\n\tz ");
        assert_eq!(list, ["ghbdtn", "hf,jnf", "z"]);
    }
}
