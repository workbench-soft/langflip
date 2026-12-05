//! Windows: a window to edit both word lists, a word per line, on a thread of its own.
//!
//! A modal loop on the main thread would drop the messages the hooks post there.

use std::cell::RefCell;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::mpsc::Sender;

use rust_i18n::t;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_BTNFACE, CreateFontIndirectW, HBRUSH, HFONT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, SystemParametersInfoForDpi};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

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

unsafe fn run(keep: &str, fix: &str, done: Sender<Lists>, main_thread: u32, wake: u32) {
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            return;
        };
        let class = WNDCLASSW {
            lpfnWndProc: Some(on_message),
            cbWndExtra: DLGWINDOWEXTRA as i32,
            hInstance: module.into(),
            hIcon: LoadIconW(Some(module.into()), PCWSTR(1 as _)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as _),
            lpszClassName: w!("LangflipExceptions"),
            ..Default::default()
        };
        RegisterClassW(&class);
        let dpi = GetDpiForSystem();
        let px = |v: i32| v * dpi as i32 / 96;
        let (width, height) = (px(540), px(500));
        let x = (GetSystemMetrics(SM_CXSCREEN) - width) / 2;
        let y = (GetSystemMetrics(SM_CYSCREEN) - height) / 2;
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let title = HSTRING::from(t!("exceptions.title").as_ref());
        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("LangflipExceptions"),
            &title,
            style,
            x,
            y,
            width,
            height,
            None,
            None,
            Some(module.into()),
            None,
        ) else {
            return;
        };
        OPEN.store(hwnd.0 as isize, Ordering::Release);
        let font = message_font(dpi);
        let child = |class: PCWSTR, text: &str, style: u32, ex: u32, id: i32, rect: [i32; 4]| {
            let [x, y, w, h] = rect.map(px);
            let text = HSTRING::from(text);
            let handle = CreateWindowExW(
                WINDOW_EX_STYLE(ex),
                class,
                &text,
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(style),
                x,
                y,
                w,
                h,
                Some(hwnd),
                Some(HMENU(id as _)),
                Some(module.into()),
                None,
            )
            .unwrap_or_default();
            SendMessageW(
                handle,
                WM_SETFONT,
                Some(WPARAM(font.0 as usize)),
                Some(LPARAM(1)),
            );
            handle
        };
        let edit = (WS_TABSTOP | WS_VSCROLL).0
            | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN | ES_NOHIDESEL) as u32;
        let button = WS_TABSTOP.0;
        let client_edge = WS_EX_CLIENTEDGE.0;
        child(
            w!("STATIC"),
            &t!("exceptions.keep"),
            0,
            0,
            0,
            [16, 12, 244, 20],
        );
        let keep = child(w!("EDIT"), keep, edit, client_edge, 10, [16, 34, 244, 340]);
        child(
            w!("STATIC"),
            &t!("exceptions.fix"),
            0,
            0,
            0,
            [272, 12, 244, 20],
        );
        let fix = child(w!("EDIT"), fix, edit, client_edge, 11, [272, 34, 244, 340]);
        child(
            w!("STATIC"),
            &t!("exceptions.hint"),
            0,
            0,
            0,
            [16, 382, 500, 36],
        );
        let save = button | BS_DEFPUSHBUTTON as u32;
        child(
            w!("BUTTON"),
            &t!("exceptions.save"),
            save,
            0,
            ID_SAVE,
            [300, 426, 104, 28],
        );
        let cancel = button | BS_PUSHBUTTON as u32;
        child(
            w!("BUTTON"),
            &t!("exceptions.cancel"),
            cancel,
            0,
            ID_CANCEL,
            [412, 426, 104, 28],
        );
        WINDOW.with_borrow_mut(|w| {
            *w = Some(Window {
                keep,
                fix,
                done,
                main_thread,
                wake,
            })
        });
        // The first ShowWindow of a process takes the start mode, hidden when the task starts Langflip.
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        if !IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        }
        let _ = SetForegroundWindow(hwnd);
        let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(Some(keep));
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            // Tab moves between the fields, Esc cancels, Enter in a list starts a new line.
            if !IsDialogMessageW(hwnd, &msg).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

/// The font Windows uses in its dialogs, at the screen's scale.
unsafe fn message_font(dpi: u32) -> HFONT {
    let mut metrics = NONCLIENTMETRICSW {
        cbSize: size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    unsafe {
        let _ = SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS.0,
            metrics.cbSize,
            Some(&mut metrics as *mut _ as *mut _),
            0,
            dpi,
        );
        CreateFontIndirectW(&metrics.lfMessageFont)
    }
}

unsafe fn text(edit: HWND) -> String {
    unsafe {
        let mut buf = vec![0u16; GetWindowTextLengthW(edit) as usize + 1];
        let len = GetWindowTextW(edit, &mut buf);
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

unsafe extern "system" fn on_message(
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

#[cfg(test)]
mod tests {
    #[test]
    fn a_pasted_list_becomes_words() {
        let list = super::words("Ghbdtn\r\nghbdtn  hf,jnf\n\n\tz ");
        assert_eq!(list, ["ghbdtn", "hf,jnf", "z"]);
    }
}
