use super::*;

#[test]
fn a_marker_keeps_the_keys_waiting_for_the_next_fix() {
    start();
    PENDING.set(true);
    MARKERS.set(2);
    hold_key(&marker(), false);
    assert!(PENDING.get());
    assert_eq!(MARKERS.get(), 1);
    MARKERS.set(0);
    PENDING.set(false);
}

#[test]
fn keys_after_a_fix_read_in_its_layout_until_the_window_takes_it() {
    start();
    let other = current_lang().map_or(Lang::Ru, Lang::other);
    let lang = with_state(|s| {
        s.expect = Some((other, Instant::now()));
        layout(s)
    });
    assert_eq!(lang, Some(Some(other)));
    let lang = with_state(|s| {
        s.expect = Some((other, Instant::now() - LAYOUT_WAIT));
        layout(s)
    });
    assert_eq!(lang, Some(current_lang()));
}

#[test]
fn a_hook_call_inside_another_drops_the_word() {
    start();
    let inner = with_state(|s| {
        s.engine
            .key(Stroke::new(Key::G, false, false), Some(Lang::En));
        with_state(|_| ())
    });
    assert_eq!(inner, Some(None));
    assert!(!word_in_progress());
}

#[test]
fn a_missed_key_leaves_the_word_as_typed() {
    start();
    with_state(|_| with_state(|_| ()));
    assert_eq!(with_state(|s| s.skip_word), Some(true));
    // The G key: the engine skips it, since the screen holds a key it missed.
    assert_eq!(
        with_state(|s| on_key(s, &press(0x47, 0x22), true)),
        Some(false)
    );
    assert!(!word_in_progress());
    with_state(|s| on_key(s, &press(VK_SPACE.0.into(), 0x39), true));
    assert_eq!(with_state(|s| s.skip_word), Some(false));
}
