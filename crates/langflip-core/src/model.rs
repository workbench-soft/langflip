//! Letter-triple tables and dictionaries for both languages, read from `model/langflip.model`.

use std::collections::HashMap;

use crate::layout::Lang;

mod dictionary;
mod reader;
use dictionary::Dictionary;
use reader::Reader;

/// The log probability one character outside the alphabet adds. It sits below any real triple.
const UNKNOWN_CHAR: f32 = -9.0;

pub struct LangModel {
    index: HashMap<char, usize>,
    size: usize,
    log_probs: Vec<f32>,
    dictionary: Dictionary,
    /// Words of 1 to 3 letters outside the dictionary, kept for their frequency only.
    short: Dictionary,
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

pub struct Model {
    en: LangModel,
    ru: LangModel,
}

#[derive(Debug)]
pub struct ModelError(&'static str);

impl std::fmt::Display for ModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "bad model file: {}", self.0)
    }
}

impl std::error::Error for ModelError {}

impl Model {
    pub fn from_bytes(bytes: &[u8]) -> Result<Model, ModelError> {
        let mut r = Reader { bytes };
        if r.take(4)? != b"LFM2" {
            return Err(ModelError("wrong magic"));
        }
        let mut langs = HashMap::new();
        for _ in 0..2 {
            let tag = r.take(2)?;
            let alphabet: Vec<char> = r.text()?.chars().collect();
            let size = alphabet.len() + 1;
            let log_probs = r
                .take(size * size * size * 4)?
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&b| f32::from_le_bytes(b))
                .collect();
            let dictionary = Dictionary::new(r.text()?);
            let short = Dictionary::new(r.text()?);
            let index = alphabet
                .iter()
                .enumerate()
                .map(|(i, &c)| (c, i + 1))
                .collect();
            let model = LangModel {
                index,
                size,
                log_probs,
                dictionary,
                short,
            };
            langs.insert(tag.to_vec(), model);
        }
        let en = langs
            .remove(&b"en"[..])
            .ok_or(ModelError("no English part"))?;
        let ru = langs
            .remove(&b"ru"[..])
            .ok_or(ModelError("no Russian part"))?;
        Ok(Model { en, ru })
    }

    pub fn lang(&self, lang: Lang) -> &LangModel {
        match lang {
            Lang::En => &self.en,
            Lang::Ru => &self.ru,
        }
    }
}
