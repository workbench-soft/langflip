use langflip_core::{Engine, Lang, Model, layout};
use std::collections::HashSet;

fn engine() -> Engine {
    Engine::new(
        Model::from_bytes(include_bytes!("../../../model/langflip.model")).unwrap(),
        HashSet::new(),
        HashSet::new(),
    )
}

fn type_keys(engine: &mut Engine, text: &str, lang: Lang) {
    for key in layout::strokes_for(text, lang).unwrap() {
        assert!(engine.key(key, Some(lang)).is_none());
    }
}

fn switched(engine: &mut Engine) {
    type_keys(engine, "ghb", Lang::En);
    let key = layout::strokes_for("d", Lang::En).unwrap()[0];
    let fix = engine.key(key, Some(Lang::En)).unwrap();
    assert_eq!(fix.text, "прив");
    assert_eq!(fix.switch_to, Lang::Ru);
}

fn undo_prefix(engine: &mut Engine) {
    switched(engine);
    let fix = engine.undo().unwrap();
    assert_eq!(fix.erase, 4);
    assert_eq!(fix.text, "ghbd");
    assert_eq!(fix.switch_to, Lang::En);
    assert!(!fix.retype_end);
    assert!(engine.undo().is_none());
}

#[test]
fn repeated_undo_changes_only_the_current_word() {
    let mut e = engine();
    undo_prefix(&mut e);
    type_keys(&mut e, "tn", Lang::En);
    assert!(e.end_word(Some(Lang::En)).is_none());
    assert!(e.keep_words.is_empty() && e.fix_words.is_empty());
    undo_prefix(&mut e);
    type_keys(&mut e, "tn", Lang::En);
    assert!(e.keep_words.is_empty() && e.fix_words.is_empty());
    assert!(e.end_word(Some(Lang::En)).is_none());
    assert!(e.keep_words.is_empty() && e.fix_words.is_empty());
    switched(&mut e);
}

#[test]
fn uncertain_visible_word_is_not_rewritten() {
    for current in [Some(Lang::En), None] {
        let mut e = engine();
        switched(&mut e);
        let key = layout::strokes_for("t", Lang::En).unwrap()[0];
        assert!(e.key(key, current).is_none());
        assert!(e.undo().is_none());
        assert!(e.keep_words.is_empty() && e.fix_words.is_empty());
    }
}

#[test]
fn reset_or_deletion_abandons_pending_undo() {
    for reset in [true, false] {
        let mut e = engine();
        undo_prefix(&mut e);
        if reset {
            e.reset();
        } else {
            for _ in 0..4 {
                e.backspace(false);
            }
        }
        undo_prefix(&mut e);
        type_keys(&mut e, "tn", Lang::En);
        assert!(e.end_word(Some(Lang::En)).is_none());
        assert!(e.keep_words.is_empty() && e.fix_words.is_empty());
    }
}

#[test]
fn ordinary_active_word_is_not_an_undo_target() {
    let mut e = engine();
    type_keys(&mut e, "abc", Lang::En);
    assert!(e.undo().is_none());
}
