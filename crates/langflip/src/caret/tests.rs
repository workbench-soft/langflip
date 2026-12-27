use super::{Caret, Reading, automation::decode_text};
use std::sync::mpsc::channel;

impl Caret {
    pub(crate) fn with_result(id: u64, text: &str) -> Self {
        Self::with_reading(id, Reading::Settled(text.to_owned()))
    }

    pub(crate) fn with_early_result(id: u64, text: &str) -> Self {
        Self::with_reading(id, Reading::Early(text.to_owned()))
    }

    fn with_reading(id: u64, reading: Reading) -> Self {
        let (requests, _) = channel();
        let (outbox, results) = channel();
        outbox.send((id, reading)).unwrap();
        Self { requests, results }
    }
}
use windows::core::BSTR;

#[test]
fn page_text_cannot_supply_a_prefix_at_the_editor_start() {
    use super::automation::inside_editor;

    assert!(!inside_editor(0, -1));
    assert!(!inside_editor(0, 0));
    assert!(!inside_editor(-1, -1));
    assert!(!inside_editor(1, 1));
    assert!(inside_editor(1, -1));
    assert!(inside_editor(1, 0));
}

#[test]
fn preserves_utf16_caret_text() {
    for text in ["", "hello", "привет", "a😀б", "a\0b"] {
        assert_eq!(decode_text(&BSTR::from(text)), text);
    }
}

#[test]
fn replaces_incomplete_surrogates() {
    assert_eq!(decode_text(&BSTR::from_wide(&[0xd800, 0x0061])), "�a");
}
