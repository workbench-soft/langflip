use super::*;

#[test]
fn undo_after_a_switch_while_typed() {
    let mut e = engine();
    for _ in 0..3 {
        assert!(type_word(&mut e, "ghbdtn", Lang::En).is_some());
        let undo = e.undo().unwrap();
        assert_eq!(undo.text, "ghbdtn");
        assert_eq!(undo.erase, 7);
        assert_eq!(undo.switch_to, Lang::En);
    }
    assert!(type_word(&mut e, "ghbdtn", Lang::En).is_some());
}

#[test]
fn undo_puts_the_word_back() {
    let mut e = engine();
    type_word(&mut e, "ghbdtn", Lang::En).unwrap();
    let undo = e.undo().unwrap();
    assert_eq!(undo.text, "ghbdtn");
    assert_eq!(undo.erase, 7);
    assert_eq!(undo.switch_to, Lang::En);
    assert!(e.keep_words.is_empty());
}

#[test]
fn the_second_undo_preserves_the_lists() {
    let mut e = engine();
    type_word(&mut e, "ghbdtn", Lang::En).unwrap();
    e.undo().unwrap();
    type_word(&mut e, "ghbdtn", Lang::En).unwrap();
    e.undo().unwrap();
    assert!(e.keep_words.is_empty());
    assert!(type_word(&mut e, "ghbdtn", Lang::En).is_some());
}

#[test]
fn undos_do_not_learn_words() {
    let mut e = engine();
    type_word(&mut e, "ghbdtn", Lang::En).unwrap();
    e.undo().unwrap();
    type_word(&mut e, "hf,jnf", Lang::En).unwrap();
    e.undo().unwrap();
    assert!(e.keep_words.is_empty());
    assert!(type_word(&mut e, "ghbdtn", Lang::En).is_some());
}

#[test]
fn convert_turns_the_word_being_typed() {
    let mut e = engine();
    for s in layout::strokes_for("ghb", Lang::En).unwrap() {
        assert_eq!(e.key(s, Some(Lang::En)), None);
    }
    let fix = e.convert(Some(Lang::En)).unwrap();
    assert_eq!(fix.text, "при");
    assert_eq!(fix.erase, 3);
    assert!(!fix.retype_end);
}

#[test]
fn convert_turns_the_last_word() {
    let mut e = engine();
    assert_eq!(type_word(&mut e, "hello", Lang::En), None);
    let fix = e.convert(Some(Lang::En)).unwrap();
    assert_eq!(fix.text, "руддщ");
    assert_eq!(fix.erase, 6);
    assert!(fix.retype_end);
}
