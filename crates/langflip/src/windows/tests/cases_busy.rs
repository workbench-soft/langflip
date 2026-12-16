use super::*;
use langflip_core::layout::{char_for, strokes_for};

#[test]
fn a_busy_caret_notification_leaves_the_reply_for_the_next_key() {
    start();
    with_state(|s| {
        let stroke = Stroke::new(Key::R, false, false);
        assert!(track_stroke(s, stroke, Some(Lang::En), 100).is_none());
        lose_focus_word(s);
        s.caret = Caret::with_result(s.caret_id, "r");
        go_on_with_caret_word();
        assert!(MISSED.get().is_none());
    });
    with_state(|s| {
        apply_ready_caret(s);
        assert_eq!(s.engine.word_len(), 1);
        assert!(!s.skip_word);
        for (time, key) in [(101, Key::F), (102, Key::R)] {
            let stroke = Stroke::new(key, false, false);
            assert!(track_stroke(s, stroke, Some(Lang::En), time).is_none());
        }
        let fix = s.engine.end_word(Some(Lang::En)).unwrap();
        assert_eq!((fix.erase, fix.text.as_str()), (3, "как"));
    });
}

#[test]
fn a_busy_hook_health_check_keeps_the_first_word_in_both_layouts() {
    for (typed, expected, lang) in [
        ("фввкуыы", "address", Lang::Ru),
        ("ghbdtn", "привет", Lang::En),
    ] {
        start();
        let strokes = strokes_for(typed, lang).unwrap();
        let mut screen = String::new();
        let mut current = lang;
        with_state(|s| {
            let first = strokes[0];
            assert!(track_stroke(s, first, Some(lang), 100).is_none());
            screen.push(char_for(first, lang));
            check_hooks();
            assert!(MISSED.get().is_none());
        });
        with_state(|s| {
            assert_eq!(s.engine.word_len(), 1);
            assert!(!s.skip_word);
            for (time, &stroke) in (101..).zip(&strokes[1..]) {
                if let Some(fix) = track_stroke(s, stroke, Some(current), time) {
                    apply_fix(&mut screen, &mut current, fix);
                } else {
                    screen.push(char_for(stroke, current));
                }
            }
            if let Some(fix) = s.engine.end_word(Some(current)) {
                apply_fix(&mut screen, &mut current, fix);
            }
        });
        assert_eq!(screen, expected);
        assert_eq!(current, lang.other());
    }
}

fn apply_fix(screen: &mut String, current: &mut Lang, fix: Fix) {
    for _ in 0..fix.erase {
        screen.pop().expect("fix must not erase existing text");
    }
    screen.push_str(&fix.text);
    *current = fix.switch_to;
}
