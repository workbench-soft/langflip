use super::dictionary::Dictionary;
use std::collections::HashMap;

/// The log probability one character outside the alphabet adds. It sits below any real triple.
const UNKNOWN_CHAR: f32 = -9.0;

pub struct LangModel {
    pub(super) index: HashMap<char, usize>,
    pub(super) size: usize,
    pub(super) log_probs: Vec<f32>,
    pub(super) dictionary: Dictionary,
    /// Words of 1 to 3 letters outside the dictionary, kept for their frequency only.
    pub(super) short: Dictionary,
}

impl LangModel {
    /// Mean log probability per letter of a lowercase word, with start and end marks.
    pub fn score(&self, word: &str) -> f32 {
        self.score_with_end(word, true)
    }

    /// [`LangModel::score`] for the start of a word: no end mark.
    pub fn score_start(&self, start: &str) -> f32 {
        self.score_with_end(start, false)
    }

    fn score_with_end(&self, word: &str, end: bool) -> f32 {
        let mut prev = [0usize, 0usize];
        let mut total = 0.0;
        let mut steps = 0;
        let end = end.then_some(None);
        for c in word.chars().map(Some).chain(end) {
            let code = match c {
                None => 0,
                Some(c) => match self.index.get(&c) {
                    Some(&i) => i,
                    None => {
                        // A punctuation mark breaks the word, so the next letter starts afresh.
                        total += UNKNOWN_CHAR;
                        steps += 1;
                        prev = [0, 0];
                        continue;
                    }
                },
            };
            total += self.log_probs[(prev[0] * self.size + prev[1]) * self.size + code];
            steps += 1;
            prev = [prev[1], code];
        }
        total / steps as f32
    }

    pub fn contains(&self, word: &str) -> bool {
        self.dictionary.contains(word)
    }

    /// The Zipf frequency of a lowercase word: 7 for the most common words, 0 for a word the
    /// model lacks.
    pub fn zipf(&self, word: &str) -> f32 {
        self.dictionary
            .zipf(word)
            .or_else(|| self.short.zipf(word))
            .unwrap_or(0.0)
    }

    /// True when some dictionary word starts with these lowercase letters.
    pub fn starts_word(&self, start: &str) -> bool {
        self.dictionary.starts_word(start)
    }
}
