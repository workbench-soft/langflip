//! Indexed key-to-character table, in Key discriminant order.

use super::Key;

mod reverse;
pub(super) use reverse::stroke_for;

// Each row: key, English lower, English shifted, Russian lower.
pub(super) const TABLE: [(Key, char, char, char); 43] = [
    (Key::A, 'a', 'A', 'ф'),
    (Key::B, 'b', 'B', 'и'),
    (Key::C, 'c', 'C', 'с'),
    (Key::D, 'd', 'D', 'в'),
    (Key::E, 'e', 'E', 'у'),
    (Key::F, 'f', 'F', 'а'),
    (Key::G, 'g', 'G', 'п'),
    (Key::H, 'h', 'H', 'р'),
    (Key::I, 'i', 'I', 'ш'),
    (Key::J, 'j', 'J', 'о'),
    (Key::K, 'k', 'K', 'л'),
    (Key::L, 'l', 'L', 'д'),
    (Key::M, 'm', 'M', 'ь'),
    (Key::N, 'n', 'N', 'т'),
    (Key::O, 'o', 'O', 'щ'),
    (Key::P, 'p', 'P', 'з'),
    (Key::Q, 'q', 'Q', 'й'),
    (Key::R, 'r', 'R', 'к'),
    (Key::S, 's', 'S', 'ы'),
    (Key::T, 't', 'T', 'е'),
    (Key::U, 'u', 'U', 'г'),
    (Key::V, 'v', 'V', 'м'),
    (Key::W, 'w', 'W', 'ц'),
    (Key::X, 'x', 'X', 'ч'),
    (Key::Y, 'y', 'Y', 'н'),
    (Key::Z, 'z', 'Z', 'я'),
    (Key::BracketLeft, '[', '{', 'х'),
    (Key::BracketRight, ']', '}', 'ъ'),
    (Key::Semicolon, ';', ':', 'ж'),
    (Key::Quote, '\'', '"', 'э'),
    (Key::Comma, ',', '<', 'б'),
    (Key::Period, '.', '>', 'ю'),
    (Key::Backquote, '`', '~', 'ё'),
    // Digits type the same in both layouts. With Shift they give other signs, and the
    // platform layer clears the word on them.
    (Key::Digit1, '1', '!', '1'),
    (Key::Digit2, '2', '@', '2'),
    (Key::Digit3, '3', '#', '3'),
    (Key::Digit4, '4', '$', '4'),
    (Key::Digit5, '5', '%', '5'),
    (Key::Digit6, '6', '^', '6'),
    (Key::Digit7, '7', '&', '7'),
    (Key::Digit8, '8', '*', '8'),
    (Key::Digit9, '9', '(', '9'),
    (Key::Digit0, '0', ')', '0'),
];

const _: () = {
    let mut i = 0;
    while i < TABLE.len() {
        assert!(TABLE[i].0 as usize == i);
        i += 1;
    }
    assert!(TABLE.len() == Key::Digit0 as usize + 1);
};

pub(super) fn row(key: Key) -> &'static (Key, char, char, char) {
    &TABLE[key as usize]
}

#[cfg(test)]
mod tests;
