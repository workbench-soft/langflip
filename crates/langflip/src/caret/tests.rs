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
fn preserves_utf16_caret_text() {
    for text in ["", "hello", "привет", "a😀б", "a\0b"] {
        assert_eq!(decode_text(&BSTR::from(text)), text);
    }
}

#[test]
fn replaces_incomplete_surrogates() {
    assert_eq!(decode_text(&BSTR::from_wide(&[0xd800, 0x0061])), "�a");
}
