use super::*;

pub(super) fn source() -> Option<CGEventSource> {
    CGEventSource::new(CGEventSourceStateID::HIDSystemState).ok()
}

pub(super) fn post_key(code: u16, down: bool, flags: CGEventFlags, tag: i64) {
    let Some(event) = source().and_then(|src| CGEvent::new_keyboard_event(src, code, down).ok())
    else {
        return;
    };
    event.set_flags(flags);
    event.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, tag);
    event.post(CGEventTapLocation::Session);
}

pub(super) fn post_text(units: &[u16]) {
    for down in [true, false] {
        let Some(event) = source().and_then(|src| CGEvent::new_keyboard_event(src, 0, down).ok())
        else {
            return;
        };
        event.set_string_from_utf16_unchecked(units);
        event.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, TAG_OWN);
        event.post(CGEventTapLocation::Session);
    }
}

pub(super) fn send_fix(s: &mut State, fix: Fix, end_key: Option<u16>) {
    s.pending = true;
    let none = CGEventFlags::CGEventFlagNull;
    for _ in 0..fix.erase {
        post_key(KeyCode::DELETE, true, none, TAG_OWN);
        post_key(KeyCode::DELETE, false, none, TAG_OWN);
    }
    // One event carries at most 20 UTF-16 units.
    let units: Vec<u16> = fix.text.encode_utf16().collect();
    for chunk in units.chunks(20) {
        post_text(chunk);
    }
    if let Some(key) = end_key {
        post_key(key, true, none, TAG_OWN);
        post_key(key, false, none, TAG_OWN);
    }
    post_key(KEY_MARKER, false, none, TAG_END);
    switch_layout(fix.switch_to);
}
