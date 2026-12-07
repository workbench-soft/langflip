use super::decode_text;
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
