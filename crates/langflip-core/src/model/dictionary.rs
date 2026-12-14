//! Compact dictionary storage: adjacent words share their boundary offset.

mod buckets;
use buckets::Buckets;
use std::ops::Range;

pub(super) struct Dictionary {
    text: String,
    /// Sorted words share boundaries; the last offset is the end of the text.
    offsets: Vec<u32>,
    /// Zipf frequencies times 10, in word order.
    zipf: Vec<u8>,
    buckets: Buckets,
}

impl Dictionary {
    /// Reads lines of a word, a tab and its Zipf frequency times 10.
    pub(super) fn new(text: &str) -> Self {
        let mut words: Vec<(&str, u8)> = text
            .split('\n')
            .filter(|l| !l.is_empty())
            .map(|l| match l.split_once('\t') {
                Some((w, z)) => (w, z.parse().unwrap_or(0)),
                None => (l, 0),
            })
            .collect();
        words.sort_unstable();
        let mut joined = String::with_capacity(text.len());
        let mut offsets = Vec::with_capacity(words.len() + 1);
        offsets.push(0);
        for (word, _) in &words {
            joined.push_str(word);
            offsets.push(joined.len() as u32);
        }
        Self {
            text: joined,
            offsets,
            zipf: words.iter().map(|&(_, z)| z).collect(),
            buckets: Buckets::new(&words),
        }
    }

    fn word(&self, i: usize) -> &str {
        &self.text[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }

    fn len(&self) -> usize {
        self.offsets.len() - 1
    }

    fn partition_point(&self, range: Range<usize>, mut pred: impl FnMut(&str) -> bool) -> usize {
        let mut low = range.start;
        let mut high = range.end;
        while low < high {
            let mid = low + (high - low) / 2;
            if pred(self.word(mid)) {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        low
    }

    fn find(&self, word: &str) -> Option<usize> {
        let range = self.buckets.range(word);
        let start = range.start;
        self.partition_point(range, |w| w <= word)
            .checked_sub(1)
            .filter(|&i| i >= start && self.word(i) == word)
    }

    pub(super) fn contains(&self, word: &str) -> bool {
        self.find(word).is_some()
    }

    pub(super) fn zipf(&self, word: &str) -> Option<f32> {
        self.find(word).map(|i| f32::from(self.zipf[i]) / 10.0)
    }

    pub(super) fn starts_word(&self, start: &str) -> bool {
        if start.is_empty() {
            return self.len() != 0;
        }
        let range = self.buckets.range(start);
        let end = range.end;
        let i = self.partition_point(range, |w| w < start);
        i < end && self.word(i).starts_with(start)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod search_tests;
