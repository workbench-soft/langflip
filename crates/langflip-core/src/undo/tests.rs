use std::collections::HashSet;

use crate::{Engine, Lang, Model, layout};

fn fixed_word(word: &str) -> Engine {
    let bytes = include_bytes!("../../../../model/langflip.model");
    let model = Model::from_bytes(bytes).unwrap();
    let mut e = Engine::new(model, HashSet::new(), HashSet::new());
    let mut current = Lang::En;
    for s in layout::strokes_for(word, Lang::En).unwrap() {
        if let Some(fix) = e.key(s, Some(current)) {
            current = fix.switch_to;
        }
    }
    e.end_word(Some(current));
    e
}

#[test]
fn undo_after_enter_or_tab_only_switches_the_layout() {
    let undo = fixed_word("ghbdtn").undo().unwrap();
    let after_enter = undo.for_end_key(false);
    assert_eq!((after_enter.erase, after_enter.text.as_str()), (0, ""));
    assert!(!after_enter.retype_end && after_enter.switch_to == Lang::En);
}

#[test]
fn undo_after_space_types_the_word_again() {
    let undo = fixed_word("ghbdtn").undo().unwrap().for_end_key(true);
    assert_eq!((undo.erase, undo.text.as_str()), (7, "ghbdtn"));
    assert!(undo.retype_end);
}

#[test]
fn undo_after_enter_still_counts_toward_an_exception() {
    let mut e = fixed_word("ghbdtn");
    e.undo().unwrap().for_end_key(false);
    for s in layout::strokes_for("ghbdtn", Lang::En).unwrap() {
        e.key(s, Some(Lang::En));
    }
    e.end_word(Some(Lang::En));
    e.undo().unwrap().for_end_key(false);
    assert!(e.keep_words.contains("ghbdtn"));
}
