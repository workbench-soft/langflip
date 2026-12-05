use super::*;

pub(super) fn lang_of(hkl: HKL) -> Option<Lang> {
    match hkl.0 as usize & 0x3FF {
        0x09 => Some(Lang::En),
        0x19 => Some(Lang::Ru),
        _ => None,
    }
}

/// The layout of the window in front. Another language turns fixing off for the word.
pub(super) fn current_lang() -> Option<Lang> {
    window_lang(unsafe { GetForegroundWindow() })
}

/// The layout the keys typed now land in. A window that hasn't taken the layout of the last fix
/// yet still types in it, since Windows hands it the switch before the keys.
pub(super) fn layout(s: &mut State) -> Option<Lang> {
    let now = current_lang();
    match s.expect {
        Some((lang, at)) if now != Some(lang) && at.elapsed() < LAYOUT_WAIT => Some(lang),
        _ => {
            s.expect = None;
            now
        }
    }
}

pub(super) fn window_lang(hwnd: HWND) -> Option<Lang> {
    unsafe {
        let thread = GetWindowThreadProcessId(hwnd, None);
        lang_of(GetKeyboardLayout(thread))
    }
}

/// The window the tray icon shows and switches. The taskbar in front doesn't count.
pub(super) fn target() -> Option<HWND> {
    with_state(|s| s.target).filter(|h| !h.is_invalid())
}

/// Appends a line to the decision log. Tests write none.
pub(super) fn debug(line: std::fmt::Arguments) {
    if !cfg!(test) {
        crate::log::write(line);
    }
}

/// Asks the window to switch to the first installed layout of this language.
pub(super) unsafe fn switch_layout(hwnd: HWND, lang: Lang) {
    unsafe {
        let mut list = [HKL::default(); 32];
        let count = GetKeyboardLayoutList(Some(&mut list)) as usize;
        let found = list[..count].iter().find(|&&h| lang_of(h) == Some(lang));
        debug(format_args!(
            "switch to {lang:?}: {found:?} of {:?}",
            &list[..count]
        ));
        if let Some(hkl) = found {
            let _ = PostMessageW(
                Some(hwnd),
                WM_INPUTLANGCHANGEREQUEST,
                WPARAM(0),
                LPARAM(hkl.0 as isize),
            );
        }
    }
}
