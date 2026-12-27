//! Windows: reads the text before the caret through UI Automation, on a thread of its own.
//!
//! A UI Automation call waits on the app in front, at times for long. The hooks run on the main
//! thread, and Windows drops a hook that keeps it waiting, so the call runs here instead.

mod automation;
mod retry;
use automation::text_before_caret;

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation};
use windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW;

/// How long to wait after a click or a key, so the app has moved its caret.
const SETTLE: Duration = Duration::from_millis(40);

struct Request {
    id: u64,
    confirm_early: bool,
}

pub enum Reading {
    Early(String),
    Settled(String),
}

pub struct Caret {
    requests: Sender<Request>,
    results: Receiver<(u64, Reading)>,
}

impl Caret {
    /// Starts the thread. Each result posts `wake` to `main_thread`.
    pub fn start(main_thread: u32, wake: u32) -> Caret {
        let (requests, inbox) = channel::<Request>();
        let (outbox, results) = channel();
        std::thread::spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let Ok(uia) =
                CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
            else {
                return;
            };
            let publish = |id, reading| {
                if outbox.send((id, reading)).is_err() {
                    return false;
                }
                let _ = PostThreadMessageW(main_thread, wake, WPARAM(0), LPARAM(0));
                true
            };
            let mut next = None;
            while let Some(first) = next.take().or_else(|| inbox.recv().ok()) {
                let request = inbox.try_iter().last().unwrap_or(first);
                if request.confirm_early
                    && let Ok(Some(text)) = text_before_caret(&uia, true)
                    && !publish(request.id, Reading::Early(text))
                {
                    return;
                }
                std::thread::sleep(SETTLE);
                let request = inbox.try_iter().last().unwrap_or(request);
                let text = text_before_caret(&uia, false)
                    .ok()
                    .flatten()
                    .unwrap_or_default();
                let reading = retry::after_settle(request.confirm_early, text, || {
                    if retry::superseded(&mut next, &inbox) {
                        return None;
                    }
                    text_before_caret(&uia, true).ok().flatten()
                });
                if !publish(request.id, reading) {
                    return;
                }
            }
        });
        Caret { requests, results }
    }

    /// Asks for the text before the caret. Each answer carries `id`.
    pub fn request(&self, id: u64, confirm_early: bool) {
        let _ = self.requests.send(Request { id, confirm_early });
    }

    /// Prefer the latest answer when several are ready.
    pub fn take(&self) -> Option<(u64, Reading)> {
        self.results.try_iter().last()
    }
}

#[cfg(test)]
mod tests;
