use super::*;
use langflip_core::layout::{char_for, strokes_for};

#[test]
fn the_first_word_can_be_fixed_before_the_settled_read() {
    for (typed, expected, lang) in [
        ("rfr", "как", Lang::En),
        ("пше", "git", Lang::Ru),
        ("ult", "где", Lang::En),
        ("ytn", "нет", Lang::En),
    ] {
        start();
        with_state(|s| {
            let strokes = strokes_for(typed, lang).unwrap();
            track_stroke(s, strokes[0], Some(lang), 100);
            lose_focus_word(s);
            let read = s.caret_id;
            for (time, &stroke) in (101..).zip(&strokes[1..]) {
                track_stroke(s, stroke, Some(lang), time);
            }
            s.caret = Caret::with_early_result(read, &char_for(strokes[0], lang).to_string());
            s.expect = Some((lang, Instant::now()));
            assert!(on_key(s, &press(VK_SPACE.0.into(), 0x39), true));
            let (fix, end) = s.queued.take().unwrap();
            assert_eq!(
                (fix.erase, fix.text.as_str(), end),
                (3, expected, Some(VK_SPACE.0))
            );
        });
        PENDING.set(false);
        MARKERS.set(0);
        PENDING_AT.set(None);
    }
}

#[test]
fn an_early_mismatch_leaves_the_settled_read_in_charge() {
    start();
    with_state(|s| {
        track_stroke(s, Stroke::new(Key::R, false, false), Some(Lang::En), 100);
        lose_focus_word(s);
        let read = s.caret_id;
        s.caret = Caret::with_early_result(read, "Windows");
        apply_ready_caret(s);
        assert_eq!(s.engine.word_len(), 0);
        assert_eq!(s.caret_id, read);

        apply_caret_word(s, read, "Windows");
        assert_eq!(s.engine.word_len(), 7);
        assert!(s.engine.convert(Some(Lang::En)).is_none());
    });
}

#[test]
fn a_superseded_early_read_cannot_recover_a_word() {
    start();
    with_state(|s| {
        track_stroke(s, Stroke::new(Key::R, false, false), Some(Lang::En), 100);
        lose_focus_word(s);
        let read = s.caret_id;
        end_caret_read(s, VK_SPACE);
        s.caret = Caret::with_early_result(read, "r");
        apply_ready_caret(s);
        assert_eq!(s.engine.word_len(), 0);
    });
}
