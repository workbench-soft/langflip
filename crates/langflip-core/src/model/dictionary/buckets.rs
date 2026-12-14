//! Contiguous search ranges in UTF-8 order, with finer buckets for Cyrillic.

use std::ops::Range;

// Split each of the two Cyrillic lead bytes into its 64 continuation bytes.
const COUNT: usize = 256 + 2 * 63;

pub(super) struct Buckets([u32; COUNT + 1]);

fn bucket(word: &str) -> usize {
    match word.as_bytes() {
        [0xd0, second, ..] => 0xd0 + usize::from(*second - 0x80),
        [0xd1, second, ..] => 0xd0 + 64 + usize::from(*second - 0x80),
        [first, ..] if *first > 0xd1 => usize::from(*first) + 126,
        [first, ..] => usize::from(*first),
        [] => 0,
    }
}

impl Buckets {
    pub(super) fn new(words: &[(&str, u8)]) -> Self {
        let mut bounds = [0; COUNT + 1];
        for &(word, _) in words {
            bounds[bucket(word) + 1] += 1;
        }
        let mut sum = 0;
        for bound in &mut bounds {
            sum += *bound;
            *bound = sum;
        }
        Self(bounds)
    }

    pub(super) fn range(&self, word: &str) -> Range<usize> {
        let i = bucket(word);
        self.0[i] as usize..self.0[i + 1] as usize
    }
}
