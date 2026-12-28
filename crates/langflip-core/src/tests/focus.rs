use super::*;

#[test]
fn a_word_lost_to_a_focus_change_goes_on() {
    let mut e = engine();
    type_keys(&mut e, "rf", Lang::En);
    e.reset();
    assert!(e.continue_word("Скажи rf").is_some());
    type_keys(&mut e, "r", Lang::En);
    assert_eq!(e.end_word(Some(Lang::En)).unwrap().text, "как");

    // A key typed before the app answered joins the word.
    let mut e = engine();
    type_keys(&mut e, "rf", Lang::En);
    e.reset();
    type_keys(&mut e, "r", Lang::En);
    assert!(e.continue_word("Скажи rfr").is_some());
    assert_eq!(e.end_word(Some(Lang::En)).unwrap().text, "как");

    // Another word on screen: the letters typed onto it stay as typed.
    let mut e = engine();
    type_keys(&mut e, "rf", Lang::En);
    e.reset();
    assert_eq!(e.continue_word("Windows"), Some((7, Lang::En)));
    type_keys(&mut e, "r", Lang::En);
    assert_eq!(e.end_word(Some(Lang::En)), None);

    // A longer word holding the lost one is another word.
    let mut e = engine();
    type_keys(&mut e, "rf", Lang::En);
    e.reset();
    e.continue_word("barf");
    type_keys(&mut e, "r", Lang::En);
    assert_eq!(e.end_word(Some(Lang::En)), None);
}
