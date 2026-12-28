use super::*;

#[test]
fn conversion_is_one_time() {
    let mut e = engine();
    assert_eq!(type_word(&mut e, "c", Lang::En), None);
    assert_eq!(e.convert(Some(Lang::En)).unwrap().text, "с");
    assert!(e.fix_words.is_empty());
    assert!(type_word(&mut e, "c", Lang::En).is_none());

    // A longer word converted by hand joins no list.
    let mut e = engine();
    type_word(&mut e, "hello", Lang::En);
    e.convert(Some(Lang::En)).unwrap();
    assert!(e.fix_words.is_empty());
}

#[test]
fn backspace_right_after_a_fix_preserves_the_lists() {
    let mut e = engine();
    type_word(&mut e, "ytn", Lang::En).unwrap();
    e.backspace(true);
    assert!(e.keep_words.is_empty());
    e.reset();
    assert!(type_word(&mut e, "ytn", Lang::En).is_some());
}

#[test]
fn ctrl_z_right_after_a_fix_preserves_the_lists() {
    let mut e = engine();
    e.fix_words.insert("z".to_owned());
    type_word(&mut e, "z", Lang::En).unwrap();
    e.reject();
    e.reset();
    assert!(e.keep_words.is_empty() && e.fix_words.contains("z"));
    assert!(type_word(&mut e, "z", Lang::En).is_some());
}

#[test]
fn ctrl_z_after_a_focus_change_still_preserves_the_lists() {
    let mut e = engine();
    type_word(&mut e, "ytn", Lang::En).unwrap();
    e.reset();
    assert!(e.reject());
    assert!(e.keep_words.is_empty());

    // A switch while typed, then a focus change drops the word before Ctrl+Z.
    let mut e = engine();
    for s in layout::strokes_for("ghbd", Lang::En).unwrap() {
        e.key(s, Some(Lang::En));
    }
    e.reset();
    assert!(e.reject());
    assert!(e.keep_words.is_empty());

    // Another window: its Ctrl+Z undoes something else.
    let mut e = engine();
    type_word(&mut e, "ytn", Lang::En).unwrap();
    e.forget_fix();
    assert!(!e.reject() && e.keep_words.is_empty());
}
