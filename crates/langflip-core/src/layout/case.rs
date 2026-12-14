//! Case conversion for the two fixed keyboard alphabets.

use super::{Lang, Stroke, is_letter, table::row};

/// The character the stroke types in this layout. Caps Lock flips the case of letters only.
pub fn char_for(stroke: Stroke, lang: Lang) -> char {
    let &(_, en, en_shift, ru) = row(stroke.key);
    let letter = is_letter(stroke.key, lang);
    let upper = if letter {
        stroke.shift ^ stroke.caps
    } else {
        stroke.shift
    };
    match lang {
        Lang::En if upper => en_shift,
        Lang::En => en,
        Lang::Ru if upper => russian_upper(ru),
        Lang::Ru => ru,
    }
}

// The fixed Russian layout contains а–я, ё and ASCII digits only.
// Cyrillic lowercase and uppercase letter ranges differ by exactly 32.
fn russian_upper(c: char) -> char {
    match c {
        'а'..='я' => char::from_u32(c as u32 - 32).unwrap_or(c),
        'ё' => 'Ё',
        _ => c,
    }
}

#[cfg(test)]
mod tests;
