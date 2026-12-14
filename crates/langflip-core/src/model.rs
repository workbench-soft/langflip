//! Letter-triple tables and dictionaries for both languages, read from `model/langflip.model`.

use std::collections::HashMap;

use crate::layout::Lang;

mod dictionary;
mod language;
mod reader;
use dictionary::Dictionary;
pub use language::LangModel;
use reader::Reader;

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
