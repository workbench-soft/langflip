use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;

use rust_i18n::t;
use windows::Win32::Graphics::Gdi::{COLOR_BTNFACE, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use super::controls::create_controls;
use super::message::on_message;
use super::{Lists, OPEN, WINDOW, Window};

pub(super) unsafe fn run(keep: &str, fix: &str, done: Sender<Lists>, main_thread: u32, wake: u32) {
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
        let (keep, fix) = create_controls(hwnd, module, dpi, keep, fix);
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
