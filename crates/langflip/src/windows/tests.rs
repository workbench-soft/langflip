use super::*;
use langflip_core::Model;
use std::collections::HashSet;

/// A fresh state on this test's thread, with no tray.
pub(super) fn start() {
    let model = Model::from_bytes(include_bytes!("../../../../model/langflip.model")).unwrap();
    let engine = Engine::new(model, HashSet::new(), HashSet::new());
    STATE.with(|s| *s.borrow_mut() = Some(State::new(engine, Settings::default(), None)));
}

/// True when the engine holds keys of a word being typed.
pub(super) fn word_in_progress() -> bool {
    with_state(|s| s.engine.convert(Some(Lang::En)).is_some()).unwrap()
}
mod cases_1;
mod cases_2;
mod cases_3;
mod cases_busy;
mod cases_caret;
mod cases_dispatch;
mod cases_focus;

/// The end marker of a fix or a replay.
pub(super) fn marker() -> KBDLLHOOKSTRUCT {
    KBDLLHOOKSTRUCT {
        vkCode: VK_MARKER.into(),
        dwExtraInfo: TAG_END,
        ..Default::default()
    }
}

/// A key press from the keyboard.
pub(super) fn press(vk: u32, scan: u32) -> KBDLLHOOKSTRUCT {
    KBDLLHOOKSTRUCT {
        vkCode: vk,
        scanCode: scan,
        ..Default::default()
    }
}

/// Types the keys at these scan codes and Space in `lang`. Returns the first fix it queued
/// and the layout that fix switches to. A fix can come before Space, while the word is typed.
pub(super) fn type_in(scans: &[u32], lang: Lang) -> Option<(String, Lang)> {
    start();
    let fix = with_state(|s| {
        // The window in front may have another layout, so the test sets the one keys land in.
        s.expect = Some((lang, Instant::now()));
        let mut first = None;
        for &scan in scans {
            on_key(s, &press(0x41, scan), true);
            if let Some((fix, _)) = s.queued.take() {
                s.expect = Some((fix.switch_to, Instant::now()));
                first = first.or(Some((fix.text, fix.switch_to)));
            }
        }
        on_key(s, &press(VK_SPACE.0.into(), 0x39), true);
        first.or_else(|| s.queued.take().map(|(fix, _)| (fix.text, fix.switch_to)))
    });
    PENDING.set(false);
    MARKERS.set(0);
    fix.flatten()
}
