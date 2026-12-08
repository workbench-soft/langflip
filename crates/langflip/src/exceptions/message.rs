use std::sync::atomic::Ordering;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::{ID_CANCEL, ID_SAVE, OPEN, WINDOW, words};

unsafe fn text(edit: HWND) -> String {
    unsafe {
        let mut buf = vec![0u16; GetWindowTextLengthW(edit) as usize + 1];
        let len = GetWindowTextW(edit, &mut buf);
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

pub(super) unsafe extern "system" fn on_message(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_COMMAND => {
                let id = (wparam.0 & 0xFFFF) as i32;
                if id == ID_SAVE {
                    WINDOW.with_borrow(|w| {
                        if let Some(w) = w {
                            let lists = (words(&text(w.keep)), words(&text(w.fix)));
                            if w.done.send(lists).is_ok() {
                                let _ =
                                    PostThreadMessageW(w.main_thread, w.wake, WPARAM(0), LPARAM(0));
                            }
                        }
                    });
                }
                if id == ID_SAVE || id == ID_CANCEL {
                    let _ = DestroyWindow(hwnd);
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                OPEN.store(0, Ordering::Release);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefDlgProcW(hwnd, msg, wparam, lparam),
        }
    }
}
