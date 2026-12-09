//! Judges a word while it is still being typed, from its first letters.

use std::collections::HashSet;

use super::{MIN_LETTERS, letters};
use crate::layout::{Lang, Stroke, in_word, text_for};
use crate::model::Model;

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
