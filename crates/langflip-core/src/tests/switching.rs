use super::*;

#[test]
fn words_with_digits() {
    assert_eq!(fixed("ьз3", Lang::Ru).as_deref(), Some("mp3"));
    assert_eq!(fixed("зы4", Lang::Ru).as_deref(), Some("ps4"));
    for (word, lang) in [("mp3", Lang::En), ("2026", Lang::En), ("2026", Lang::Ru)] {
        assert_eq!(fixed(word, lang), None, "{word}");
    }
}

#[test]
fn switches_while_typed() {
    let mut e = engine();
    let strokes = layout::strokes_for("ghbdtn", Lang::En).unwrap();
    let fixes: Vec<_> = strokes
        .iter()
        .map(|&s| e.key(s, Some(Lang::En)).map(|f| (f.erase, f.text)))
        .collect();
    assert_eq!(fixes[..3], [None, None, None]);
    assert_eq!(fixes[3], Some((3, "прив".to_owned())));
    assert_eq!(fixes[4..], [None, None]);
    assert_eq!(e.end_word(Some(Lang::Ru)), None);
}

#[test]
fn a_word_ended_in_a_third_layout_leaves_no_switch_behind() {
    let mut e = engine();
    for s in layout::strokes_for("ghbd", Lang::En).unwrap() {
        e.key(s, Some(Lang::En));
    }
    // Alt+Shift went on to a third layout, such as Ukrainian, before Space.
    assert_eq!(e.end_word(None), None);
    assert!(e.undo().is_none());
    assert!(type_word(&mut e, "ghbdtn", Lang::En).is_some());
}

#[test]
fn waits_on_punctuation_and_known_starts() {
    let mut e = engine();
    for s in layout::strokes_for("hello,", Lang::En).unwrap() {
        assert_eq!(e.key(s, Some(Lang::En)), None);
    }
}
