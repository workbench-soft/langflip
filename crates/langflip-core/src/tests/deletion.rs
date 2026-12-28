use super::*;

#[test]
fn backspace_later_keeps_nothing() {
    let mut e = engine();
    type_word(&mut e, "ytn", Lang::En).unwrap();
    e.end_word(Some(Lang::Ru));
    e.backspace(true);
    let mut e2 = engine();
    type_word(&mut e2, "ghbdtn", Lang::En).unwrap();
    e2.key(
        layout::strokes_for("а", Lang::Ru).unwrap()[0],
        Some(Lang::Ru),
    );
    e2.backspace(false);
    assert!(e.keep_words.is_empty() && e2.keep_words.is_empty());
}

#[test]
fn backspace_right_after_a_switch_while_typed_preserves_both_lists() {
    let mut e = engine();
    let mut current = Lang::En;
    for s in layout::strokes_for("ghbd", Lang::En).unwrap() {
        if let Some(fix) = e.key(s, Some(current)) {
            current = fix.switch_to;
        }
    }
    e.backspace(false);
    // The keys of «д» and «т», then Space.
    for s in layout::strokes_for("дт", Lang::Ru).unwrap() {
        assert_eq!(e.key(s, Some(current)), None);
    }
    assert_eq!(e.end_word(Some(current)), None);
    assert!(e.keep_words.is_empty());
}
