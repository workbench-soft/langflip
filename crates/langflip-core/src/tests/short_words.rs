//! Short words: frequency decides them, and punctuation after them.

use super::*;

#[test]
fn keeps_common_short_words_with_punctuation() {
    for word in ["it", "it.", "It.", "IT.", "it,", "is."] {
        let mut e = engine();
        type_keys(&mut e, word, Lang::En);
        assert_eq!(e.end_word(Some(Lang::En)), None, "{word}");
        type_keys(&mut e, word, Lang::En);
        assert_eq!(e.sign(Sign::Slash, true, Some(Lang::En)), None, "{word}");
    }
}

#[test]
fn short_punctuation_words_still_respect_manual_fixes() {
    assert_eq!(fixed("ufk.", Lang::En).as_deref(), Some("галю"));
    assert_eq!(fixed("dc.", Lang::En).as_deref(), Some("всю"));
    let mut e = engine();
    e.fix_words.insert("it.".to_owned());
    let fix = type_word(&mut e, "it.", Lang::En).unwrap();
    assert_eq!((fix.text.as_str(), fix.switch_to), ("шею", Lang::Ru));
    e.keep_words.insert("it.".to_owned());
    assert_eq!(type_word(&mut e, "it.", Lang::En), None);
}

#[test]
fn fixes_words_of_3_letters() {
    for (typed, lang, word) in [
        ("rfr", Lang::En, "как"),
        ("ytn", Lang::En, "нет"),
        ("еру", Lang::Ru, "the"),
    ] {
        assert_eq!(fixed(typed, lang).as_deref(), Some(word), "{typed}");
    }
}

#[test]
fn short_words_change_when_the_other_word_is_far_more_frequent() {
    for (typed, lang, word) in [
        ("z", Lang::En, "я"),
        ("Z", Lang::En, "Я"),
        ("d", Lang::En, "в"),
        ("yt", Lang::En, "не"),
        ("nj", Lang::En, "то"),
        ("z,", Lang::En, "я,"),
        ("ш", Lang::Ru, "i"),
        ("шт", Lang::Ru, "in"),
        ("пше", Lang::Ru, "git"),
        ("пшеб", Lang::Ru, "git,"),
        ("ерую", Lang::Ru, "the."),
    ] {
        assert_eq!(fixed(typed, lang).as_deref(), Some(word), "{typed}");
    }
}

#[test]
fn short_words_close_in_frequency_wait_for_the_person() {
    // «с» is 1.8 Zipf more frequent than "c": too close to change by itself.
    let cases = [("c", Lang::En, "с"), ("mm", Lang::En, "ьь")];
    for (typed, lang, _) in cases {
        assert_eq!(fixed(typed, lang), None, "{typed}");
    }
    let mut e = engine();
    e.fix_words.extend(["c", "mm"].map(String::from));
    for (typed, lang, word) in cases {
        type_word(&mut e, typed, lang).unwrap();
        let last = e.last.as_ref().unwrap();
        assert_eq!(last.fixed.as_deref(), Some(word), "{typed}");
    }
}

#[test]
fn keeps_short_words() {
    for (word, lang) in [
        ("a", Lang::En),
        ("i", Lang::En),
        ("is", Lang::En),
        ("the", Lang::En),
        ("я", Lang::Ru),
        ("в", Lang::Ru),
        ("не", Lang::Ru),
        ("как", Lang::Ru),
        ("x", Lang::En),
    ] {
        assert_eq!(fixed(word, lang), None, "{word}");
    }
}
