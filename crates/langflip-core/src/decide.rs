//! Picks between the word as typed and the same keys in the other layout.

use std::collections::HashSet;

use crate::layout::{Lang, Stroke, in_word, text_for};
use crate::model::Model;

/// Words with fewer letters wait for the end key and change by frequency.
pub const MIN_LETTERS: usize = 4;

/// Words of fewer keys join `fix_words` when the person converts them by hand.
pub const SHORT_KEYS: usize = 3;

/// How many Zipf more frequent the other word of a short word must be: 100 times as frequent.
pub const SHORT_GAP: f32 = 2.0;

/// The lowest Zipf of a word of 2 or 3 letters to change into.
pub const SHORT_ZIPF: f32 = 3.0;

/// How many Zipf more frequent the other word must be when the typed word is a dictionary word.
pub const KNOWN_GAP: f32 = 3.0;

/// Digits type the same in both layouts, so only the other keys count.
pub fn letters(strokes: &[Stroke]) -> usize {
    strokes.iter().filter(|s| !s.key.is_digit()).count()
}

/// How much higher the other layout must score when its word is outside the dictionary.
/// `mise run eval` measures the effect of a change.
pub const THRESHOLD: f32 = 1.0;

/// The part of a word to convert: `strokes[..convert]` change layout, the rest stays as typed.
#[derive(Debug, PartialEq, Eq)]
pub struct Choice {
    pub convert: usize,
    pub text: String,
}

/// Returns the replacement text when the word was typed in the wrong layout.
pub fn decide(
    model: &Model,
    strokes: &[Stroke],
    current: Lang,
    keep_words: &HashSet<String>,
    fix_words: &HashSet<String>,
) -> Option<Choice> {
    decide_with(model, strokes, current, (keep_words, fix_words), THRESHOLD)
}

/// [`decide`] with a chosen threshold, for tuning.
pub fn decide_with(
    model: &Model,
    strokes: &[Stroke],
    current: Lang,
    (keep_words, fix_words): (&HashSet<String>, &HashSet<String>),
    threshold: f32,
) -> Option<Choice> {
    let other = current.other();
    let n = strokes.len();
    // Each variant: the keys to judge, and the keys to convert.
    let mut variants = vec![(n, n)];
    if let Some(last) = strokes.last() {
        // "hello," ends in a comma in English, though the same key types «б» in Russian.
        if !in_word(last.key, current) {
            variants.push((n - 1, n - 1));
        // "руддщю" is "hello." typed in Russian: the «ю» turns into the full stop too.
        } else if !in_word(last.key, other) && n > 1 {
            variants.push((n - 1, n));
        }
    }

    let (cur, oth) = (model.lang(current), model.lang(other));
    let whole_zipf = cur.zipf(&text_for(strokes, current).to_lowercase());
    // Each pick: the keys to convert, a dictionary word, the score gain, and whether only the
    // frequency of a short word chose it. A frequency pick comes last, so "ufk." stays «галю».
    let mut scored = Vec::new();
    for (len, convert) in variants {
        let part = &strokes[..len];
        // «шею» is a word as typed, so its «ю» stays a letter.
        if letters(part) == 0 || (convert > len && whole_zipf > 0.0) {
            continue;
        }
        let typed = text_for(part, current).to_lowercase();
        if keep_words.contains(&typed) {
            return None;
        }
        let typed_known = cur.contains(&typed);
        if !part.iter().all(|s| in_word(s.key, other)) {
            if typed_known && part.len() >= SHORT_KEYS {
                return None;
            }
            continue;
        }
        let swapped = text_for(part, other).to_lowercase();
        let swapped_known = oth.contains(&swapped);
        let gap = oth.zipf(&swapped) - cur.zipf(&typed);
        if fix_words.contains(&typed) {
            scored.push((convert, true, f32::INFINITY, false));
            continue;
        }
        // A short word scores too noisily: frequency decides it, at its end only.
        if letters(part) < MIN_LETTERS {
            // Prefer a frequent typed word plus punctuation to a much rarer converted word.
            // Still judge the variant without the punctuation, and honour explicit fixes above.
            if let Some(stem) = typed.strip_suffix('.').or_else(|| typed.strip_suffix(','))
                && cur.contains(stem)
                && cur.zipf(stem) - oth.zipf(&swapped) >= SHORT_GAP
            {
                continue;
            }
            // A one letter word of the other layout is in its dictionary: «я», «в», "a", "i".
            let target = match letters(part) {
                1 => swapped_known,
                _ => oth.zipf(&swapped) >= SHORT_ZIPF,
            };
            let by_dict = part.len() >= SHORT_KEYS && swapped_known && !typed_known;
            if by_dict {
                scored.push((convert, true, f32::INFINITY, false));
            } else if target && gap >= SHORT_GAP {
                scored.push((convert, true, f32::INFINITY, true));
            } else if typed_known && part.len() >= SHORT_KEYS {
                return None;
            }
            continue;
        }
        if typed_known {
            // A rare dictionary word gives way only to a far more frequent one.
            if swapped_known && gap >= KNOWN_GAP {
                scored.push((convert, true, f32::INFINITY, false));
                continue;
            }
            return None;
        }
        let gain = oth.score(&swapped) - cur.score(&typed);
        scored.push((convert, swapped_known, gain, false));
    }

    let pick = scored
        .iter()
        .find(|&&(_, known, gain, freq)| known && gain > 0.0 && !freq)
        .or_else(|| {
            scored
                .iter()
                .find(|&&(_, _, gain, freq)| gain > threshold && !freq)
        })
        .or_else(|| scored.iter().find(|&&(.., freq)| freq))?;
    let len = pick.0;
    let mut text = text_for(&strokes[..len], other);
    text.push_str(&text_for(&strokes[len..], current));
    Some(Choice { convert: len, text })
}

/// How much higher the other layout must score on the first letters of a word.
/// `mise run eval` measures the effect of a change.
pub const PREFIX_GAIN: f32 = 1.0;

/// Returns the text in the other layout when a word still being typed is in the wrong layout.
pub fn decide_prefix(
    model: &Model,
    strokes: &[Stroke],
    current: Lang,
    keep_words: &HashSet<String>,
) -> Option<String> {
    decide_prefix_with(model, strokes, current, keep_words, PREFIX_GAIN)
}

/// [`decide_prefix`] with a chosen gain, for tuning.
pub fn decide_prefix_with(
    model: &Model,
    strokes: &[Stroke],
    current: Lang,
    keep_words: &HashSet<String>,
    gain: f32,
) -> Option<String> {
    let other = current.other();
    // "hello," may end here, and Space decides it.
    let last = strokes.last()?;
    if letters(strokes) < MIN_LETTERS
        || !in_word(last.key, current)
        || !strokes.iter().all(|s| in_word(s.key, other))
    {
        return None;
    }
    let typed = text_for(strokes, current).to_lowercase();
    if model.lang(current).starts_word(&typed) || keep_words.iter().any(|w| w.starts_with(&typed)) {
        return None;
    }
    let swapped = text_for(strokes, other).to_lowercase();
    if !model.lang(other).starts_word(&swapped) {
        return None;
    }
    let typed_score = model.lang(current).score_start(&typed);
    let swapped_score = model.lang(other).score_start(&swapped);
    (swapped_score - typed_score > gain).then(|| text_for(strokes, other))
}
