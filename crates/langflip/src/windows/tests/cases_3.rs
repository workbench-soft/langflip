use super::*;

#[test]
fn a_word_in_the_wrong_layout_gets_a_fix_both_ways() {
    // ghbdtn: the keys of «привет» in the English layout.
    let (text, to) = type_in(&[0x22, 0x23, 0x30, 0x20, 0x14, 0x31], Lang::En).unwrap();
    assert!(
        "привет".starts_with(&text) && text.chars().count() >= 4,
        "{text}"
    );
    assert_eq!(to, Lang::Ru);
    // руддщ: the keys of hello in the Russian layout.
    let (text, to) = type_in(&[0x23, 0x12, 0x26, 0x26, 0x18], Lang::Ru).unwrap();
    assert!(
        "hello".starts_with(&text) && text.chars().count() >= 4,
        "{text}"
    );
    assert_eq!(to, Lang::En);
}

#[test]
fn the_layout_reads_stop_on_an_idle_pc() {
    start();
    wake_poll();
    assert_ne!(POLL_TIMER.get(), 0);
    for _ in 1..POLL_TICKS {
        poll_tick();
    }
    assert_ne!(POLL_TIMER.get(), 0);
    poll_tick();
    assert_eq!(POLL_TIMER.get(), 0);
}

#[test]
fn an_admin_window_in_front_keeps_the_layout_reads() {
    start();
    with_state(|s| s.above = true);
    wake_poll();
    for _ in 0..POLL_TICKS * 2 {
        poll_tick();
    }
    assert_ne!(POLL_TIMER.get(), 0);
    with_state(|s| s.above = false);
    poll_tick();
    assert_eq!(POLL_TIMER.get(), 0);
}

#[test]
fn a_fix_on_its_way_keeps_the_layout_reads() {
    start();
    wake_poll();
    PENDING.set(true);
    PENDING_AT.set(Some(Instant::now()));
    for _ in 0..POLL_TICKS {
        poll_tick();
    }
    assert_ne!(POLL_TIMER.get(), 0);
    PENDING.set(false);
    poll_tick();
    assert_eq!(POLL_TIMER.get(), 0);
}

#[test]
fn keys_wait_behind_a_fix_while_the_state_is_in_use() {
    start();
    PENDING.set(true);
    let held = with_state(|_| hold_key(&press(0x47, 0x22), true));
    assert_eq!(held, Some(Some(true)));
    assert_eq!(HELD.take().len(), 1);
    PENDING.set(false);
}
