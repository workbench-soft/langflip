use super::*;

/// The key at this US position, from its scan code. Scan codes follow the key, not the layout.
pub(super) fn key_for_scan(scan: u32) -> Option<Key> {
    Some(match scan {
        0x02 => Key::Digit1,
        0x03 => Key::Digit2,
        0x04 => Key::Digit3,
        0x05 => Key::Digit4,
        0x06 => Key::Digit5,
        0x07 => Key::Digit6,
        0x08 => Key::Digit7,
        0x09 => Key::Digit8,
        0x0A => Key::Digit9,
        0x0B => Key::Digit0,
        0x10 => Key::Q,
        0x11 => Key::W,
        0x12 => Key::E,
        0x13 => Key::R,
        0x14 => Key::T,
        0x15 => Key::Y,
        0x16 => Key::U,
        0x17 => Key::I,
        0x18 => Key::O,
        0x19 => Key::P,
        0x1A => Key::BracketLeft,
        0x1B => Key::BracketRight,
        0x1E => Key::A,
        0x1F => Key::S,
        0x20 => Key::D,
        0x21 => Key::F,
        0x22 => Key::G,
        0x23 => Key::H,
        0x24 => Key::J,
        0x25 => Key::K,
        0x26 => Key::L,
        0x27 => Key::Semicolon,
        0x28 => Key::Quote,
        0x29 => Key::Backquote,
        0x2C => Key::Z,
        0x2D => Key::X,
        0x2E => Key::C,
        0x2F => Key::V,
        0x30 => Key::B,
        0x31 => Key::N,
        0x32 => Key::M,
        0x33 => Key::Comma,
        0x34 => Key::Period,
        _ => return None,
    })
}

/// The sign key at this scan code: a key that types a sign in both layouts, or a digit with Shift.
pub(super) fn sign_for_scan(scan: u32, shift: bool) -> Option<Sign> {
    Some(match scan {
        // The digit keys 1 to 9, then 0.
        0x02..=0x0B if shift => Sign::ShiftDigit(((scan - 1) % 10) as u8),
        0x0C => Sign::Minus,
        0x0D => Sign::Equal,
        0x2B => Sign::Backslash,
        0x35 => Sign::Slash,
        _ => return None,
    })
}

pub(super) fn is_modifier(vk: VIRTUAL_KEY) -> bool {
    matches!(
        vk,
        VK_SHIFT
            | VK_CONTROL
            | VK_MENU
            | VK_CAPITAL
            | VK_LWIN
            | VK_RWIN
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_LMENU
            | VK_RMENU
    )
}

pub(super) fn pressed(vk: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(vk.0.into()) < 0 }
}
