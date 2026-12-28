use super::*;

#[test]
fn keys_in_the_word_layout_stay() {
    let mut e = engine();
    assert_eq!(e.continue_word("Скажи при"), Some((3, Lang::Ru)));
    assert_eq!(go_on(&mut e, "ятно", Lang::Ru), []);
    assert_eq!(e.continue_word("test"), Some((4, Lang::En)));
    assert_eq!(go_on(&mut e, "ing", Lang::En), []);
}

#[test]
fn keys_in_the_other_layout_stay_on_a_word_on_screen() {
    let mut e = engine();
    e.continue_word("привет");
    assert_eq!(go_on(&mut e, "cndbt", Lang::En), []);
    e.continue_word("hel");
    assert_eq!(go_on(&mut e, "дщ", Lang::Ru), []);
}

#[test]
fn a_sign_that_may_end_the_word_waits_for_the_next_key() {
    // «трубка» typed in English: "nhe," may be an English word and its comma.
    let mut e = engine();
    let switched: Vec<bool> = layout::strokes_for("nhe,rf", Lang::En)
        .unwrap()
        .into_iter()
        .map(|s| e.key(s, Some(Lang::En)).is_some())
        .collect();
    assert_eq!(switched, [false, false, false, false, true, false]);
}

#[test]
fn a_mixed_word_stays_as_typed() {
    let mut e = engine();
    e.continue_word("Windows");
    assert_eq!(go_on(&mut e, "ом", Lang::Ru), []);
}

#[test]
fn backspace_after_space_goes_on_with_the_word() {
    let mut e = engine();
    assert_eq!(type_word(&mut e, "работ", Lang::Ru), None);
    e.backspace(true);
    assert_eq!(go_on(&mut e, "f", Lang::En), []);

    // Enter may have sent the word away.
    let mut e = engine();
    type_word(&mut e, "работ", Lang::Ru);
    e.backspace(false);
    assert!(e.buffer.is_empty() && e.word_lang.is_none());
}

#[test]
fn backspace_after_a_second_space_starts_a_new_word() {
    let mut e = engine();
    assert!(type_word(&mut e, "ytn", Lang::En).is_some());
    // A second Space, then Backspace takes it back.
    assert_eq!(e.end_word(Some(Lang::Ru)), None);
    e.backspace(true);
    assert_eq!(go_on(&mut e, "hello", Lang::En), []);
}

#[test]
fn backspace_into_the_old_word_lets_it_go() {
    let mut e = engine();
    e.continue_word("ab");
    for _ in 0..3 {
        e.backspace(true);
    }
    assert!(e.buffer.is_empty() && e.word_lang.is_none());
}
