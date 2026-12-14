use super::*;

fn key(s: &mut State, key: Key, time: u32) {
    assert!(track_stroke(s, Stroke::new(key, false, false), Some(Lang::En), time).is_none());
}

#[test]
fn first_word_survives_delayed_focus_and_stale_caret_read() {
    start();
    with_state(|s| {
        let old = s.caret_id;
        key(s, Key::R, 101);
        update_focus(s, (1, 2, 3), false, 100);
        assert_eq!(s.engine.word_len(), 1);
        assert_ne!(s.caret_id, old);
        apply_caret_word(s, old, "Windows");
        key(s, Key::F, 102);
        key(s, Key::R, 103);
        let fix = s.engine.end_word(Some(Lang::En)).unwrap();
        assert_eq!((fix.erase, fix.text.as_str()), (3, "как"));
    });
}

#[test]
fn actual_focus_change_and_equal_tick_still_drop_the_word() {
    start();
    with_state(|s| {
        for time in [100, 101] {
            key(s, Key::R, 100);
            update_focus(s, (1, 2, time as i32), false, time);
            assert_eq!(s.engine.word_len(), 0);
            assert_eq!(s.word_started_at, None);
        }
    });
}

#[test]
fn delayed_password_focus_drops_the_word_even_for_same_object() {
    start();
    with_state(|s| {
        update_focus(s, (1, 2, 3), false, 90);
        key(s, Key::R, 101);
        update_focus(s, (1, 2, 3), true, 100);
        assert!(s.password);
        assert_eq!(s.engine.word_len(), 0);
    });
}

#[test]
fn focus_timestamp_comparison_handles_tick_rollover() {
    start();
    with_state(|s| {
        key(s, Key::R, 1);
        update_focus(s, (1, 2, 3), false, u32::MAX);
        assert_eq!(s.engine.word_len(), 1);
        update_focus(s, (1, 2, 4), false, 2);
        assert_eq!(s.engine.word_len(), 0);
    });
}

#[test]
fn restored_existing_text_is_not_a_fresh_word() {
    start();
    with_state(|s| {
        apply_caret_word(s, s.caret_id, "Windows");
        assert_eq!(s.word_started_at, None);
        key(s, Key::R, 101);
        update_focus(s, (1, 2, 3), false, 100);
        assert_eq!(s.engine.word_len(), 0);
    });
}
