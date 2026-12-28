//! The platform-free part of Langflip: the word buffer and the decision to fix a word.
//!
//! The platform layer feeds key strokes in and applies each [`Fix`] it gets back.

mod caret_recovery;
pub mod decide;
pub mod layout;
pub mod model;
mod undo;

use std::collections::HashSet;

pub use layout::{Key, Lang, Sign, Stroke};
pub use model::{Model, ModelError};

/// What the platform layer types: `erase` Backspaces, then `text`, then a layout switch.
#[derive(Debug, PartialEq, Eq)]
pub struct Fix {
    pub erase: usize,
    pub text: String,
    pub switch_to: Lang,
    /// The end key the person pressed is part of `erase`, and the platform types it again after `text`.
    pub retype_end: bool,
}

/// The last finished word, kept for Undo, for the manual fix hotkey and for Backspace.
struct LastWord {
    strokes: Vec<Stroke>,
    /// `strokes[..kept]` were on screen before the person typed the rest.
    kept: usize,
    typed_in: Lang,
    /// Some when Langflip fixed the word: the text it typed.
    fixed: Option<String>,
    /// The layout the whole word is on screen in, None when its parts differ.
    shown_in: Option<Lang>,
    /// The sign key that ended the word, with its Shift, or None for Space, Enter and Tab.
    sign: Option<(Sign, bool)>,
}

/// The word a reset dropped, kept until the text before the caret shows whether it is still there.
struct Lost {
    buffer: Vec<Stroke>,
    kept: usize,
    word_lang: Option<Lang>,
    switched_from: Option<Lang>,
    shown: String,
    /// An earlier contiguous candidate, to be used only if the actual caret text confirms it.
    longer: Option<Box<Lost>>,
}

pub struct Engine {
    model: Model,
    buffer: Vec<Stroke>,
    /// `buffer[..kept]` type the word that was on screen before the caret, in `word_lang`.
    kept: usize,
    word_lang: Option<Lang>,
    /// Some once Langflip switched the word being typed: the layout it was typed in before.
    switched_from: Option<Lang>,
    /// A partial edit makes the original automatic replacement unsafe to undo.
    rejected: bool,
    /// The last key was a fix: a Backspace or Ctrl+Z now takes it back.
    after_fix: bool,
    last: Option<LastWord>,
    pub keep_words: HashSet<String>,
    pub fix_words: HashSet<String>,
    /// The text the word being typed has on screen, None once a key landed in an unknown layout.
    shown: Option<String>,
    /// The word the last reset dropped. A focus change inside an app drops the word being typed.
    lost: Option<Lost>,
}

impl Engine {
    pub fn new(model: Model, keep_words: HashSet<String>, fix_words: HashSet<String>) -> Engine {
        Engine {
            model,
            buffer: Vec::new(),
            kept: 0,
            word_lang: None,
            switched_from: None,
            rejected: false,
            after_fix: false,
            last: None,
            keep_words,
            fix_words,
            shown: Some(String::new()),
            lost: None,
        }
    }
}

mod boundary;
mod continuation;
mod conversion;
#[cfg(test)]
mod tests;
mod typing;
