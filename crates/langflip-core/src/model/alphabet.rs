//! Fast character codes for the model's English and Russian alphabets.

use std::collections::HashMap;

pub(super) struct CharIndex {
    ascii: [usize; 128],
    cyrillic: [usize; 96],
    other: HashMap<char, usize>,
}

impl CharIndex {
    pub(super) fn new(alphabet: &[char]) -> Self {
        let mut index = Self {
            ascii: [0; 128],
            cyrillic: [0; 96],
            other: HashMap::new(),
        };
        for (i, &c) in alphabet.iter().enumerate() {
            let code = i + 1;
            match c as usize {
                n @ 0..=127 => index.ascii[n] = code,
                n @ 0x400..=0x45f => index.cyrillic[n - 0x400] = code,
                _ => {
                    index.other.insert(c, code);
                }
            }
        }
        index
    }

    pub(super) fn get(&self, c: char) -> Option<usize> {
        let code = match c as usize {
            n @ 0..=127 => self.ascii[n],
            n @ 0x400..=0x45f => self.cyrillic[n - 0x400],
            _ => return self.other.get(&c).copied(),
        };
        (code != 0).then_some(code)
    }
}

#[cfg(test)]
mod tests;
