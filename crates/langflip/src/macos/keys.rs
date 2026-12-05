use super::*;

/// The key at this US position. Mac key codes follow the key, not the layout.
/// The sign key at this key code: a key that types a sign in both layouts, or a digit with Shift.
pub(super) fn sign_for_code(code: u16, shift: bool) -> Option<Sign> {
    let digit = match key_for_code(code) {
        Some(key) if key.is_digit() && shift => Some(key),
        _ => None,
    };
    Some(match code {
        KeyCode::ANSI_MINUS => Sign::Minus,
        KeyCode::ANSI_EQUAL => Sign::Equal,
        KeyCode::ANSI_BACKSLASH => Sign::Backslash,
        KeyCode::ANSI_SLASH => Sign::Slash,
        _ => Sign::ShiftDigit(match digit? {
            Key::Digit1 => 1,
            Key::Digit2 => 2,
            Key::Digit3 => 3,
            Key::Digit4 => 4,
            Key::Digit5 => 5,
            Key::Digit6 => 6,
            Key::Digit7 => 7,
            Key::Digit8 => 8,
            Key::Digit9 => 9,
            _ => 0,
        }),
    })
}

pub(super) fn key_for_code(code: u16) -> Option<Key> {
    Some(match code {
        KeyCode::ANSI_1 => Key::Digit1,
        KeyCode::ANSI_2 => Key::Digit2,
        KeyCode::ANSI_3 => Key::Digit3,
        KeyCode::ANSI_4 => Key::Digit4,
        KeyCode::ANSI_5 => Key::Digit5,
        KeyCode::ANSI_6 => Key::Digit6,
        KeyCode::ANSI_7 => Key::Digit7,
        KeyCode::ANSI_8 => Key::Digit8,
        KeyCode::ANSI_9 => Key::Digit9,
        KeyCode::ANSI_0 => Key::Digit0,
        KeyCode::ANSI_A => Key::A,
        KeyCode::ANSI_S => Key::S,
        KeyCode::ANSI_D => Key::D,
        KeyCode::ANSI_F => Key::F,
        KeyCode::ANSI_H => Key::H,
        KeyCode::ANSI_G => Key::G,
        KeyCode::ANSI_Z => Key::Z,
        KeyCode::ANSI_X => Key::X,
        KeyCode::ANSI_C => Key::C,
        KeyCode::ANSI_V => Key::V,
        KeyCode::ANSI_B => Key::B,
        KeyCode::ANSI_Q => Key::Q,
        KeyCode::ANSI_W => Key::W,
        KeyCode::ANSI_E => Key::E,
        KeyCode::ANSI_R => Key::R,
        KeyCode::ANSI_Y => Key::Y,
        KeyCode::ANSI_T => Key::T,
        KeyCode::ANSI_RIGHT_BRACKET => Key::BracketRight,
        KeyCode::ANSI_O => Key::O,
        KeyCode::ANSI_U => Key::U,
        KeyCode::ANSI_LEFT_BRACKET => Key::BracketLeft,
        KeyCode::ANSI_I => Key::I,
        KeyCode::ANSI_P => Key::P,
        KeyCode::ANSI_L => Key::L,
        KeyCode::ANSI_J => Key::J,
        KeyCode::ANSI_QUOTE => Key::Quote,
        KeyCode::ANSI_K => Key::K,
        KeyCode::ANSI_SEMICOLON => Key::Semicolon,
        KeyCode::ANSI_COMMA => Key::Comma,
        KeyCode::ANSI_N => Key::N,
        KeyCode::ANSI_M => Key::M,
        KeyCode::ANSI_PERIOD => Key::Period,
        KeyCode::ANSI_GRAVE => Key::Backquote,
        _ => return None,
    })
}
