use super::*;

#[test]
fn fixes_russian_typed_in_english() {
    assert_eq!(fixed("ghbdtn", Lang::En).as_deref(), Some("привет"));
    assert_eq!(fixed("hf,jnf", Lang::En).as_deref(), Some("работа"));
    assert_eq!(fixed("Vjcrdf", Lang::En).as_deref(), Some("Москва"));
    assert_eq!(fixed("k.,k.", Lang::En).as_deref(), Some("люблю"));
}

#[test]
fn fixes_english_typed_in_russian() {
    assert_eq!(fixed("руддщ", Lang::Ru).as_deref(), Some("hello"));
    assert_eq!(fixed("цщкдв", Lang::Ru).as_deref(), Some("world"));
    assert_eq!(fixed("вщтэе", Lang::Ru).as_deref(), Some("don't"));
}

#[test]
fn keeps_right_words() {
    for (word, lang) in [
        ("hello", Lang::En),
        ("hello,", Lang::En),
        ("don't", Lang::En),
        ("const", Lang::En),
        ("привет", Lang::Ru),
        ("работа", Lang::Ru),
    ] {
        assert_eq!(fixed(word, lang), None, "{word}");
    }
}

#[test]
fn a_word_as_typed_keeps_its_last_letter() {
    // «шею» and «гоню» are Russian words, though "it." and "uf" sit on the same keys.
    assert_eq!(fixed("шею", Lang::Ru), None);
    assert_eq!(fixed("ujy.", Lang::En).as_deref(), Some("гоню"));
}

#[test]
fn a_sign_ends_the_word_and_turns_with_it() {
    let mut e = engine();
    type_keys(&mut e, "rfr", Lang::En);
    // Shift+7 types "&" in English and "?" in Russian.
    let fix = e.sign(Sign::ShiftDigit(7), true, Some(Lang::En)).unwrap();
    assert_eq!((fix.erase, fix.text.as_str()), (3, "как?"));
    assert!(!fix.retype_end);
    let undo = e.undo().unwrap();
    assert_eq!((undo.erase, undo.text.as_str()), (4, "rfr&"));
    assert!(!undo.retype_end);

    let mut e = engine();
    type_keys(&mut e, "еру", Lang::Ru);
    // Shift+/ types "," in Russian and "?" in English.
    let fix = e.sign(Sign::Slash, true, Some(Lang::Ru)).unwrap();
    assert_eq!(fix.text, "the?");

    let mut e = engine();
    type_keys(&mut e, "hello", Lang::En);
    assert_eq!(e.sign(Sign::Slash, true, Some(Lang::En)), None);
}
