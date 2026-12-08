use rust_i18n::t;
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use super::font::message_font;
use super::{ID_CANCEL, ID_SAVE};

pub(super) unsafe fn create_controls(
    hwnd: HWND,
    module: HMODULE,
    dpi: u32,
    keep: &str,
    fix: &str,
) -> (HWND, HWND) {
    unsafe {
        let px = |v: i32| v * dpi as i32 / 96;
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
        (keep, fix)
    }
}
