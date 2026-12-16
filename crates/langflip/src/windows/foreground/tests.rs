use super::super::tests::start;
use super::*;
use langflip_core::layout::strokes_for;

fn enter_window(s: &mut State, handle: usize) {
    update_foreground(s, HWND(std::ptr::without_provenance_mut(handle)), |_| {
        WindowInfo {
            app: Some("editor.exe".to_owned()),
            elevated: false,
            taskbar: false,
        }
    });
}

#[test]
fn a_late_foreground_notification_leaves_the_first_word_like_the_next() {
    for (typed, expected, lang) in [("rfr", "как", Lang::En), ("пше", "git", Lang::Ru)] {
        start();
        with_state(|s| {
            enter_window(s, 1);
            enter_window(s, 2);
            for first_word in [true, false] {
                for (time, stroke) in (100..).zip(strokes_for(typed, lang).unwrap()) {
                    assert!(track_stroke(s, stroke, Some(lang), time).is_none());
                    if first_word && time == 100 {
                        // The keyboard hook has already seen window 2. The WinEvent is late.
                        enter_window(s, 2);
                    }
                }
                end_caret_read(s, VK_SPACE);
                let fix = s.engine.end_word(Some(lang)).unwrap();
                assert_eq!(
                    (fix.erase, fix.text.as_str(), fix.switch_to),
                    (3, expected, lang.other())
                );
            }
        });
    }
}

#[test]
fn a_real_window_change_discards_the_previous_input_context() {
    start();
    with_state(|s| {
        enter_window(s, 1);
        track_stroke(s, Stroke::new(Key::R, false, false), Some(Lang::En), 100);
        s.password = true;
        s.last_focus = (1, 2, 3);
        s.expect = Some((Lang::Ru, Instant::now()));
        let old_request = s.caret_id;

        enter_window(s, 2);
        apply_caret_word(s, old_request, "r");
        assert_eq!(s.engine.word_len(), 0);
        assert_eq!(s.last_focus, (0, 0, 0));
        assert!(!s.password);
        assert!(s.expect.is_none());

        apply_caret_word(s, s.caret_id, "r");
        assert!(s.engine.convert(Some(Lang::En)).is_none());
    });
}
