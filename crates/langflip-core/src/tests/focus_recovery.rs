use super::*;

#[test]
fn repeated_focus_changes_restore_only_a_matching_word() {
    let mut e = engine();
    type_keys(&mut e, "gh", Lang::En);
    e.reset_for_focus();
    type_keys(&mut e, "b", Lang::En);
    e.reset_for_focus();
    type_keys(&mut e, "dtn", Lang::En);
    assert!(e.continue_word("ghbd").is_some());
    let fix = e.end_word(Some(Lang::En)).unwrap();
    assert_eq!((fix.erase, fix.text.as_str()), (6, "привет"));
}

#[test]
fn a_different_field_does_not_restore_the_longer_candidate() {
    let mut e = engine();
    type_keys(&mut e, "gh", Lang::En);
    e.reset_for_focus();
    type_keys(&mut e, "b", Lang::En);
    e.reset_for_focus();
    assert!(e.continue_word("b").is_some());
    assert_eq!(e.word_len(), 1);
}

#[test]
fn longer_existing_word_cannot_confirm_a_lost_prefix() {
    let mut e = engine();
    type_keys(&mut e, "gh", Lang::En);
    e.reset_for_focus();
    type_keys(&mut e, "b", Lang::En);
    e.reset_for_focus();
    e.continue_word("xghb");
    assert_eq!(e.kept, 4);
}

#[test]
fn caret_snapshot_can_precede_the_last_tracked_key() {
    let mut e = engine();
    type_keys(&mut e, "rf", Lang::En);
    e.reset_for_focus();
    type_keys(&mut e, "r", Lang::En);
    assert!(e.continue_word("rf").is_some());
    assert_eq!(e.end_word(Some(Lang::En)).unwrap().text, "как");
}
