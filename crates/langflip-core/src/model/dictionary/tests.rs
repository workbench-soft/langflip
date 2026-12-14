use super::Dictionary;

#[test]
fn the_dictionary_finds_words_and_starts_in_any_order() {
    let d = Dictionary::new("мир\t45\nhello\t52\nhelp\nмирный\t31");
    assert_eq!(d.zipf("мир"), Some(4.5));
    assert_eq!(d.zipf("help"), Some(0.0));
    assert_eq!(d.zipf("hel"), None);
    assert!(d.contains("help") && d.contains("мир") && d.contains("мирный"));
    assert!(!d.contains("hel") && !d.contains("helps"));
    assert!(d.starts_word("hel") && d.starts_word("мирн"));
    assert!(!d.starts_word("hex") && !d.starts_word("мирр"));
}

#[test]
fn empty_and_duplicate_words_keep_lookup_semantics() {
    let empty = Dictionary::new("");
    assert!(!empty.contains(""));
    assert!(!empty.starts_word(""));
    assert_eq!(empty.zipf("a"), None);

    let d = Dictionary::new("b\t30\n\t11\na\t10\na\t20");
    assert_eq!(d.zipf(""), Some(1.1));
    assert_eq!(d.zipf("a"), Some(2.0));
    assert_eq!(d.zipf("b"), Some(3.0));
    assert!(d.starts_word(""));
    assert!(!d.contains("c"));
    assert!(!d.starts_word("c"));
}

#[test]
fn dictionary_offsets_halve_index_storage() {
    let count = 3_000;
    let mut input = String::new();
    for i in (0..count).rev() {
        use std::fmt::Write as _;
        writeln!(input, "word{i:04}\t42").unwrap();
    }
    let d = Dictionary::new(&input);
    let old_spans = vec![(0_u32, 0_u32); count];
    let before = old_spans.capacity() * std::mem::size_of::<(u32, u32)>();
    let after = d.offsets.capacity() * std::mem::size_of::<u32>();
    assert_eq!(before, 24_000);
    assert_eq!(after, 12_004);
    assert_eq!(d.len(), count);
    for i in 0..count {
        let word = format!("word{i:04}");
        assert_eq!(d.zipf(&word), Some(4.2));
        assert!(d.starts_word(&word));
    }
    assert!(!d.contains("word3000"));
    assert!(!d.starts_word("word3000"));
}
