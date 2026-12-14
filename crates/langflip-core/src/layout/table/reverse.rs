//! Compile-time character-to-stroke indexes derived from the shared layout table.

use super::TABLE;
use crate::layout::{Lang, Stroke};

// ASCII, the contiguous Cyrillic alphabet, then ё and Ё.
const fn slot(c: char) -> usize {
    match c {
        '\0'..='\x7f' => c as usize,
        'А'..='я' => 128 + c as usize - 'А' as usize,
        'ё' => 192,
        'Ё' => 193,
        _ => usize::MAX,
    }
}

const fn russian_upper(lower: usize) -> usize {
    match lower {
        160..=191 => lower - 32,
        192 => 193,
        _ => lower,
    }
}

const fn build<const N: usize>(lang: Lang) -> [Option<Stroke>; N] {
    let mut index = [None; N];
    let mut i = 0;
    while i < TABLE.len() {
        let (key, en, en_shift, ru) = TABLE[i];
        let (lower, upper) = match lang {
            Lang::En => (slot(en), slot(en_shift)),
            Lang::Ru => (slot(ru), russian_upper(slot(ru))),
        };
        // Preserve the first matching row and prefer an unshifted digit.
        if index[lower].is_none() {
            index[lower] = Some(Stroke {
                key,
                shift: false,
                caps: false,
            });
        }
        if index[upper].is_none() {
            index[upper] = Some(Stroke {
                key,
                shift: true,
                caps: false,
            });
        }
        i += 1;
    }
    index
}

static EN: [Option<Stroke>; 128] = build(Lang::En);
static RU: [Option<Stroke>; 194] = build(Lang::Ru);

pub(in crate::layout) fn stroke_for(c: char, lang: Lang) -> Option<Stroke> {
    let index: &[Option<Stroke>] = match lang {
        Lang::En => &EN,
        Lang::Ru => &RU,
    };
    index.get(slot(c)).copied().flatten()
}

#[cfg(test)]
mod tests;
