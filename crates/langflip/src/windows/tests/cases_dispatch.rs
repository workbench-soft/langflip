use super::*;

#[test]
fn key_release_and_modifier_do_not_mark_a_word_as_missed() {
    start();
    with_state(|s| {
        s.engine
            .key(Stroke::new(Key::R, false, false), Some(Lang::En));
        assert!(!dispatch_key(&press(0x52, 0x13), false));
        assert!(!dispatch_key(&press(VK_SHIFT.0.into(), 0x2a), true));
        assert!(MISSED.get().is_none());
    });
    assert_eq!(with_state(|s| s.engine.word_len()), Some(1));
    assert_eq!(with_state(|s| s.skip_word), Some(false));
}

#[test]
fn an_actual_missed_letter_still_prevents_a_partial_fix() {
    start();
    with_state(|s| {
        s.engine
            .key(Stroke::new(Key::R, false, false), Some(Lang::En));
        assert!(!dispatch_key(&press(0x46, 0x21), true));
        assert!(MISSED.get().is_some());
    });
    assert_eq!(with_state(|s| s.engine.word_len()), Some(0));
    assert_eq!(with_state(|s| s.skip_word), Some(true));
}

#[test]
fn pending_fix_still_holds_releases_and_modifiers() {
    start();
    PENDING.set(true);
    assert!(dispatch_key(&press(0x52, 0x13), false));
    assert!(dispatch_key(&press(VK_SHIFT.0.into(), 0x2a), true));
    assert_eq!(HELD.take().len(), 2);
    PENDING.set(false);
}

#[test]
fn first_chat_word_survives_two_focus_changes_and_delayed_message() {
    start();
    with_state(|s| {
        s.expect = Some((Lang::En, Instant::now()));
        for key in [Key::G, Key::H] {
            s.engine.key(Stroke::new(key, false, false), Some(Lang::En));
        }
        lose_focus_word(s);
        s.engine
            .key(Stroke::new(Key::B, false, false), Some(Lang::En));
        lose_focus_word(s);
        for key in [Key::D, Key::T, Key::N] {
            s.engine.key(Stroke::new(key, false, false), Some(Lang::En));
        }
        // The provider took its snapshot before the last two letters reached the app.
        s.caret = Caret::with_result(s.caret_id, "ghbd");
        assert!(on_key(s, &press(VK_SPACE.0.into(), 0x39), true));
        let (fix, end) = s.queued.take().unwrap();
        assert_eq!(
            (fix.erase, fix.text.as_str(), end),
            (6, "привет", Some(VK_SPACE.0))
        );
    });
    PENDING.set(false);
    MARKERS.set(0);
    PENDING_AT.set(None);
}

#[test]
fn a_ready_but_superseded_caret_read_is_not_restored() {
    start();
    with_state(|s| {
        let old = s.caret_id;
        drop_word(s, "window");
        s.caret = Caret::with_result(old, "Windows");
        apply_ready_caret(s);
        assert_eq!(s.engine.word_len(), 0);
    });
}
