use super::*;

#[test]
fn text_from_other_apps_is_no_key() {
    start();
    let digit_one = KBDLLHOOKSTRUCT {
        vkCode: VK_PACKET.0.into(),
        scanCode: u32::from(b'1'),
        ..Default::default()
    };
    assert!(!with_state(|s| on_key(s, &digit_one, true)).unwrap());
    assert!(!word_in_progress());
}

#[test]
fn text_from_other_apps_replays_as_text() {
    let held = Held {
        vk: VK_PACKET.0,
        scan: u16::from(b'1'),
        up: false,
        extended: false,
    };
    let ki = unsafe { replay_input(&held).Anonymous.ki };
    assert_eq!((ki.wVk.0, ki.wScan), (0, u16::from(b'1')));
    assert_eq!(ki.dwFlags, KEYEVENTF_UNICODE);
}

#[test]
fn a_stuck_fix_lets_the_keys_go() {
    start();
    PENDING.set(true);
    MARKERS.set(1);
    PENDING_AT.set(Some(Instant::now()));
    release_stuck_fix();
    assert!(PENDING.get());
    PENDING_AT.set(Some(Instant::now() - STUCK_FIX));
    release_stuck_fix();
    assert!(!PENDING.get());
    assert_eq!(MARKERS.get(), 0);
}

/// The end marker of a fix or a replay.
fn marker() -> KBDLLHOOKSTRUCT {
    KBDLLHOOKSTRUCT {
        vkCode: VK_MARKER.into(),
        dwExtraInfo: TAG_END,
        ..Default::default()
    }
}

#[test]
fn keys_wait_until_the_held_keys_replay() {
    start();
    PENDING.set(true);
    MARKERS.set(1);
    hold_key(&press(0x47, 0x22), true);
    // The fix's marker came back, but the held G hasn't replayed yet.
    assert_eq!(hold_key(&marker(), false), Some(true));
    assert!(PENDING.get());
    assert_eq!(hold_key(&press(0x48, 0x23), true), Some(true));
    assert_eq!(HELD.with_borrow(Vec::len), 2);
    HELD.take();
    replay_held();
    assert!(!PENDING.get());
}

/// A key typed again from the held ones.
fn replayed(vk: u32, scan: u32) -> KBDLLHOOKSTRUCT {
    KBDLLHOOKSTRUCT {
        dwExtraInfo: TAG_REPLAY,
        ..press(vk, scan)
    }
}

#[test]
fn replayed_keys_wait_behind_a_fix_one_of_them_started() {
    start();
    PENDING.set(true);
    MARKERS.set(1);
    assert_eq!(hold_key(&replayed(0x47, 0x22), true), None);
    // The replayed key queued a fix: the keys replayed after it wait for that fix.
    MARKERS.set(2);
    assert_eq!(hold_key(&replayed(0x48, 0x23), true), Some(true));
    assert_eq!(HELD.take().len(), 1);
    MARKERS.set(0);
    PENDING.set(false);
}
