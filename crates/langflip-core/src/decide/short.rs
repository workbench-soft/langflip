//! Short words that end in a full stop or a comma.

use super::SHORT_GAP;
use crate::model::LangModel;

/// Prefers a frequent typed word plus punctuation, such as "it.", to a much rarer converted word.
/// The variant without the punctuation is still judged, and explicit fixes come first.
pub(super) fn keeps_punctuated(
    cur: &LangModel,
    oth: &LangModel,
    typed: &str,
    swapped: &str,
) -> bool {
    typed
        .strip_suffix('.')
        .or_else(|| typed.strip_suffix(','))
        .is_some_and(|stem| cur.contains(stem) && cur.zipf(stem) - oth.zipf(swapped) >= SHORT_GAP)
}
