//! The platform-free part of Langflip: the word buffer and the decision to fix a word.
//!
//! The platform layer feeds key strokes in and applies each [`Fix`] it gets back.

pub mod decide;
pub mod layout;
pub mod model;
mod undo;

use std::collections::{HashMap, HashSet};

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
}

pub struct Engine {
    model: Model,
    buffer: Vec<Stroke>,
    /// `buffer[..kept]` type the word that was on screen before the caret, in `word_lang`.
    kept: usize,
    word_lang: Option<Lang>,
    /// Some once Langflip switched the word being typed: the layout it was typed in before.
    switched_from: Option<Lang>,
    /// An in-progress Undo is counted only when the restored word ends.
    pending_undo: Option<Lang>,
    /// The person took back the switch of the word being typed: it joins `keep_words` at its end.
    rejected: bool,
    /// The last key was a fix: a Backspace or Ctrl+Z now takes it back.
    after_fix: bool,
    /// The word as typed that Backspace or Ctrl+Z right after the fix makes an exception.
    fix_word: Option<String>,
    last: Option<LastWord>,
    pub keep_words: HashSet<String>,
    /// Words of 1 or 2 keys to fix. Shift+Pause adds them.
    pub fix_words: HashSet<String>,
    /// `keep_words` or `fix_words` changed since the platform layer last saved them.
    lists_changed: bool,
    /// Words undone once since start. The second Undo moves a word into `keep_words`.
    undone: HashMap<String, u8>,
    /// The text the word being typed has on screen, None once a key landed in an unknown layout.
    shown: Option<String>,
    /// The word the last reset dropped. A focus change inside an app drops the word being typed.
    lost: Option<Lost>,
}

/// How many times the person undoes a word's fix before Langflip keeps it.
pub const UNDOS_TO_KEEP: u8 = 2;

impl Engine {
    pub fn new(model: Model, keep_words: HashSet<String>, fix_words: HashSet<String>) -> Engine {
        Engine {
            model,
            buffer: Vec::new(),
            kept: 0,
            word_lang: None,
            switched_from: None,
            pending_undo: None,
            rejected: false,
            after_fix: false,
            fix_word: None,
            last: None,
            keep_words,
            fix_words,
            lists_changed: false,
            undone: HashMap::new(),
            shown: Some(String::new()),
            lost: None,
        }
    }

    /// A letter key, before it goes through. Returns a fix when the word so far is in the wrong
    /// layout: the platform swallows the key, and the fix types it in the other layout.
    pub fn key(&mut self, stroke: Stroke, current: Option<Lang>) -> Option<Fix> {
        self.last = None;
        self.forget_fix();
        self.buffer.push(stroke);
        self.shown = match (self.shown.take(), current) {
            (Some(mut s), Some(lang)) => {
                s.push(layout::char_for(stroke, lang));
                Some(s)
            }
            _ => None,
        };
        // Letters typed onto a word already on screen stay as typed.
        if self.switched_from.is_some() || self.word_lang.is_some() {
            return None;
        }
        let current = current?;
        let text = decide::decide_prefix(&self.model, &self.buffer, current, &self.keep_words)?;
        self.shown = Some(text.clone());
        self.switched_from = Some(current);
        self.after_fix = true;
        // A focus change may drop the word before Ctrl+Z: then the keys so far are kept.
        self.fix_word = Some(layout::text_for(&self.buffer, current).to_lowercase());
        Some(Fix {
            erase: self.buffer.len() - 1,
            text,
            switch_to: current.other(),
            retype_end: false,
        })
    }

    /// Backspace. Right after a fix it takes the fix back for good. Right after Space, when
    /// `after_space`, it erases the Space and the person goes on with the last word.
    pub fn backspace(&mut self, after_space: bool) {
        self.reject();
        let last = self.last.take();
        if self.buffer.pop().is_none() {
            if let Some(last) = last.filter(|_| after_space) {
                self.go_on_with(last);
            }
            return;
        }
        if let Some(s) = self.shown.as_mut() {
            s.pop();
        }
        self.kept = self.kept.min(self.buffer.len());
        if self.buffer.len() == self.kept {
            self.switched_from = None;
            self.rejected = false;
        }
        if self.buffer.is_empty() {
            self.word_lang = None;
            self.pending_undo = None;
        }
    }

    /// Backspace or Ctrl+Z right after a fix: the word as typed becomes an exception. Returns
    /// true when a fix came just before.
    pub fn reject(&mut self) -> bool {
        if !std::mem::take(&mut self.after_fix) {
            return false;
        }
        let word = self.fix_word.take();
        if self.switched_from.is_some() {
            self.rejected = true;
        } else if let Some(word) = word {
            self.keep(word);
        }
        true
    }

    /// The person went to another window: a Ctrl+Z there undoes something else.
    pub fn forget_fix(&mut self) {
        self.after_fix = false;
        self.fix_word = None;
    }

    /// The word the person rejected while typing it ends: all its keys, as typed, join `keep_words`.
    fn keep_rejected(&mut self, strokes: &[Stroke], kept: usize, typed_in: Option<Lang>) {
        if let Some(lang) = typed_in.filter(|_| std::mem::take(&mut self.rejected))
            && let Some(keys) = strokes.get(kept..).filter(|k| !k.is_empty())
        {
            self.keep(layout::text_for(keys, lang).to_lowercase());
        }
    }

    fn keep(&mut self, word: String) {
        self.undone.remove(&word);
        self.fix_words.remove(&word);
        self.keep_words.insert(word);
        self.lists_changed = true;
    }

    /// True once after `keep_words` or `fix_words` changed, so the platform layer saves them.
    pub fn take_lists_changed(&mut self) -> bool {
        std::mem::take(&mut self.lists_changed)
    }

    fn go_on_with(&mut self, last: LastWord) {
        let Some(lang) = last.shown_in.filter(|_| last.sign.is_none()) else {
            return;
        };
        self.shown = Some(layout::text_for(&last.strokes, lang));
        self.kept = last.strokes.len();
        self.buffer = last.strokes;
        self.word_lang = Some(lang);
    }

    /// The text before the caret, read from the app after the caret moved. Its last word becomes
    /// the start of the word being typed. Returns the number of its keys and its layout.
    pub fn continue_word(&mut self, before_caret: &str) -> Option<(usize, Lang)> {
        if self.restore_lost(before_caret) {
            return Some((self.buffer.len(), self.word_lang.unwrap_or(Lang::En)));
        }
        if !self.buffer.is_empty() {
            return None;
        }
        let (strokes, lang) = layout::word_before(before_caret)?;
        self.shown = Some(layout::text_for(&strokes, lang));
        self.kept = strokes.len();
        self.buffer = strokes;
        self.word_lang = Some(lang);
        Some((self.kept, lang))
    }

    /// A focus change inside an app dropped the word, though the text still ends with it. The
    /// word goes on as it was, with the keys typed since then. Returns true when it did.
    fn restore_lost(&mut self, before_caret: &str) -> bool {
        let Some(lost) = self.lost.take() else {
            return false;
        };
        // Keys typed since the reset join the word, unless they started a word of their own.
        let fresh = self.word_lang.is_none() && self.switched_from.is_none();
        let Some(added) = self.shown.clone().filter(|_| fresh) else {
            return false;
        };
        let lost_only = before_caret.strip_suffix(&lost.shown);
        let full = before_caret
            .strip_suffix(&added)
            .and_then(|t| t.strip_suffix(&lost.shown));
        let Some(rest) = full.or(lost_only.filter(|_| added.is_empty())) else {
            return false;
        };
        if rest.chars().last().is_some_and(char::is_alphanumeric) {
            return false;
        }
        if !added.is_empty() && (lost.switched_from.is_some() || lost.word_lang.is_some()) {
            return false;
        }
        let mut buffer = lost.buffer;
        buffer.append(&mut self.buffer);
        self.buffer = buffer;
        self.kept = lost.kept;
        self.word_lang = lost.word_lang;
        self.switched_from = lost.switched_from;
        self.shown = Some(lost.shown + &added);
        true
    }

    /// How many keys the word being typed has.
    pub fn word_len(&self) -> usize {
        self.buffer.len()
    }

    /// The caret moved, the window changed or a shortcut ran: the word is gone.
    pub fn reset(&mut self) {
        self.pending_undo = None;
        let strokes = std::mem::take(&mut self.buffer);
        self.keep_rejected(&strokes, self.kept, self.switched_from);
        let shown = self.shown.replace(String::new());
        if let Some(shown) = shown.filter(|_| !strokes.is_empty()) {
            self.lost = Some(Lost {
                buffer: strokes,
                kept: self.kept,
                word_lang: self.word_lang,
                switched_from: self.switched_from,
                shown,
            });
        }
        // A focus change can come between a fix and its Ctrl+Z, so the mark of the fix stays.
        self.last = None;
        self.kept = 0;
        self.word_lang = None;
        self.switched_from = None;
    }

    /// A sign key such as `?` or `-` finished the word. Returns the fix to apply in place of the
    /// key: the fix types the sign as the other layout gives it.
    pub fn sign(&mut self, sign: Sign, shift: bool, current: Option<Lang>) -> Option<Fix> {
        let mut fix = self.end_word(current);
        if let Some(last) = self.last.as_mut() {
            last.sign = Some((sign, shift));
        }
        if let Some(fix) = fix.as_mut() {
            fix.text.push(sign.char_for(shift, fix.switch_to));
        }
        fix
    }

    /// An end key finished the word. Returns the fix to apply before the end key goes through.
    pub fn end_word(&mut self, current: Option<Lang>) -> Option<Fix> {
        let strokes = std::mem::take(&mut self.buffer);
        let kept = std::mem::take(&mut self.kept);
        let word_lang = self.word_lang.take();
        let switched_from = self.switched_from.take();
        self.keep_rejected(&strokes, kept, switched_from);
        self.finish_pending_undo(&strokes, current);
        self.last = None;
        self.lost = None;
        self.shown = Some(String::new());
        self.forget_fix();
        // A second Space ends no word, and the word before it stays out of reach.
        if strokes.is_empty() {
            return None;
        }
        let current = current?;
        if let Some(typed_in) = switched_from {
            // Switched while typed: a second decision could flip it back.
            let fixed = Some(layout::text_for(&strokes[kept..], typed_in.other()));
            self.last = Some(LastWord {
                strokes,
                kept,
                typed_in,
                fixed,
                shown_in: Some(typed_in.other()),
                sign: None,
            });
            return None;
        }
        let (text, shown_in) = match word_lang {
            // Letters typed onto a word already on screen stay as typed.
            Some(lang) => (
                None,
                (current == lang || kept == strokes.len()).then_some(lang),
            ),
            None => {
                let lists = (&self.keep_words, &self.fix_words);
                match decide::decide_with(&self.model, &strokes, current, lists, decide::THRESHOLD)
                {
                    Some(c) => {
                        let whole = c.convert == strokes.len();
                        (Some(c.text), whole.then_some(current.other()))
                    }
                    None => (None, Some(current)),
                }
            }
        };
        let fix = text.map(|text| Fix {
            erase: strokes.len(),
            text,
            switch_to: current.other(),
            retype_end: false,
        });
        let fixed = fix.as_ref().map(|f| f.text.clone());
        self.after_fix = fixed.is_some();
        self.fix_word = fixed
            .as_ref()
            .map(|_| layout::text_for(&strokes[kept..], current).to_lowercase());
        self.last = Some(LastWord {
            strokes,
            kept,
            typed_in: current,
            fixed,
            shown_in,
            sign: None,
        });
        fix
    }

    /// A word of 1 or 2 keys the person converts by hand: Langflip fixes it from now on.
    fn fix_short(&mut self, strokes: &[Stroke], typed_in: Lang) {
        if strokes.len() < decide::SHORT_KEYS && decide::letters(strokes) > 0 {
            let word = layout::text_for(strokes, typed_in).to_lowercase();
            self.keep_words.remove(&word);
            self.fix_words.insert(word);
            self.lists_changed = true;
        }
    }

    /// Converts the keys typed of the word being typed, or of the last word, to the other layout.
    pub fn convert(&mut self, current: Option<Lang>) -> Option<Fix> {
        self.forget_fix();
        if self.buffer.len() > self.kept {
            let current = current?;
            let kept = self.kept;
            let strokes = std::mem::take(&mut self.buffer);
            self.reset();
            self.lost = None;
            if kept == 0 {
                self.fix_short(&strokes, current);
            }
            return Some(Fix {
                erase: strokes.len() - kept,
                text: layout::text_for(&strokes[kept..], current.other()),
                switch_to: current.other(),
                retype_end: false,
            });
        }
        let last = self.last.take()?;
        if last.fixed.is_some() {
            self.last = Some(last);
            return self.undo();
        }
        let target = last.typed_in.other();
        let added = &last.strokes[last.kept..];
        if last.kept == 0 {
            self.fix_short(added, last.typed_in);
        }
        let mut text = layout::text_for(added, target);
        if let Some((sign, shift)) = last.sign {
            text.push(sign.char_for(shift, target));
        }
        Some(Fix {
            erase: added.len() + 1,
            text,
            switch_to: target,
            retype_end: last.sign.is_none(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Engine {
        let bytes = include_bytes!("../../../model/langflip.model");
        Engine::new(
            Model::from_bytes(bytes).unwrap(),
            HashSet::new(),
            HashSet::new(),
        )
    }

    /// Types the word key by key and ends it with Space. A switch while typed changes the layout
    /// of the keys that follow, as on a real keyboard. Returns the last fix.
    fn type_word(engine: &mut Engine, word: &str, lang: Lang) -> Option<Fix> {
        let mut current = lang;
        let mut last = None;
        for s in layout::strokes_for(word, lang).unwrap() {
            if let Some(fix) = engine.key(s, Some(current)) {
                current = fix.switch_to;
                last = Some(fix);
            }
        }
        engine.end_word(Some(current)).or(last)
    }

    /// The word on screen after Space, or None when it stays as typed.
    fn fixed(word: &str, lang: Lang) -> Option<String> {
        let mut e = engine();
        type_word(&mut e, word, lang)?;
        let last = e.last.as_ref().unwrap();
        last.fixed.clone()
    }

    #[test]
    fn fixes_russian_typed_in_english() {
        assert_eq!(fixed("ghbdtn", Lang::En).as_deref(), Some("привет"));
        assert_eq!(fixed("hf,jnf", Lang::En).as_deref(), Some("работа"));
        assert_eq!(fixed("Vjcrdf", Lang::En).as_deref(), Some("Москва"));
        assert_eq!(fixed("k.,k.", Lang::En).as_deref(), Some("люблю"));
    }

    #[test]
    fn fixes_english_typed_in_russian() {
        assert_eq!(fixed("руддщ", Lang::Ru).as_deref(), Some("hello"));
        assert_eq!(fixed("цщкдв", Lang::Ru).as_deref(), Some("world"));
        assert_eq!(fixed("вщтэе", Lang::Ru).as_deref(), Some("don't"));
    }

    #[test]
    fn keeps_right_words() {
        for (word, lang) in [
            ("hello", Lang::En),
            ("hello,", Lang::En),
            ("don't", Lang::En),
            ("const", Lang::En),
            ("привет", Lang::Ru),
            ("работа", Lang::Ru),
        ] {
            assert_eq!(fixed(word, lang), None, "{word}");
        }
    }

    #[test]
    fn keeps_common_short_words_with_punctuation() {
        for word in ["it", "it.", "It.", "IT.", "it,", "is."] {
            let mut e = engine();
            type_keys(&mut e, word, Lang::En);
            assert_eq!(e.end_word(Some(Lang::En)), None, "{word}");
            type_keys(&mut e, word, Lang::En);
            assert_eq!(e.sign(Sign::Slash, true, Some(Lang::En)), None, "{word}");
        }
    }

    #[test]
    fn short_punctuation_words_still_respect_manual_fixes() {
        assert_eq!(fixed("ufk.", Lang::En).as_deref(), Some("галю"));
        assert_eq!(fixed("dc.", Lang::En).as_deref(), Some("всю"));
        let mut e = engine();
        e.fix_words.insert("it.".to_owned());
        let fix = type_word(&mut e, "it.", Lang::En).unwrap();
        assert_eq!((fix.text.as_str(), fix.switch_to), ("шею", Lang::Ru));
        e.keep_words.insert("it.".to_owned());
        assert_eq!(type_word(&mut e, "it.", Lang::En), None);
    }

    #[test]
    fn fixes_words_of_3_letters() {
        for (typed, lang, word) in [
            ("rfr", Lang::En, "как"),
            ("ytn", Lang::En, "нет"),
            ("еру", Lang::Ru, "the"),
        ] {
            assert_eq!(fixed(typed, lang).as_deref(), Some(word), "{typed}");
        }
    }

    #[test]
    fn short_words_change_when_the_other_word_is_far_more_frequent() {
        for (typed, lang, word) in [
            ("z", Lang::En, "я"),
            ("Z", Lang::En, "Я"),
            ("d", Lang::En, "в"),
            ("yt", Lang::En, "не"),
            ("nj", Lang::En, "то"),
            ("z,", Lang::En, "я,"),
            ("ш", Lang::Ru, "i"),
            ("шт", Lang::Ru, "in"),
            ("пше", Lang::Ru, "git"),
            ("пшеб", Lang::Ru, "git,"),
            ("ерую", Lang::Ru, "the."),
        ] {
            assert_eq!(fixed(typed, lang).as_deref(), Some(word), "{typed}");
        }
    }

    #[test]
    fn short_words_close_in_frequency_wait_for_the_person() {
        // «с» is 1.8 Zipf more frequent than "c": too close to change by itself.
        let cases = [("c", Lang::En, "с"), ("mm", Lang::En, "ьь")];
        for (typed, lang, _) in cases {
            assert_eq!(fixed(typed, lang), None, "{typed}");
        }
        let mut e = engine();
        e.fix_words.extend(["c", "mm"].map(String::from));
        for (typed, lang, word) in cases {
            type_word(&mut e, typed, lang).unwrap();
            let last = e.last.as_ref().unwrap();
            assert_eq!(last.fixed.as_deref(), Some(word), "{typed}");
        }
    }

    #[test]
    fn a_word_as_typed_keeps_its_last_letter() {
        // «шею» and «гоню» are Russian words, though "it." and "uf" sit on the same keys.
        assert_eq!(fixed("шею", Lang::Ru), None);
        assert_eq!(fixed("ujy.", Lang::En).as_deref(), Some("гоню"));
    }

    /// Types the keys of `word` in `lang` with no end key.
    fn type_keys(e: &mut Engine, word: &str, lang: Lang) {
        for s in layout::strokes_for(word, lang).unwrap() {
            assert_eq!(e.key(s, Some(lang)), None, "{word}");
        }
    }

    #[test]
    fn a_sign_ends_the_word_and_turns_with_it() {
        let mut e = engine();
        type_keys(&mut e, "rfr", Lang::En);
        // Shift+7 types "&" in English and "?" in Russian.
        let fix = e.sign(Sign::ShiftDigit(7), true, Some(Lang::En)).unwrap();
        assert_eq!((fix.erase, fix.text.as_str()), (3, "как?"));
        assert!(!fix.retype_end);
        let undo = e.undo().unwrap();
        assert_eq!((undo.erase, undo.text.as_str()), (4, "rfr&"));
        assert!(!undo.retype_end);

        let mut e = engine();
        type_keys(&mut e, "еру", Lang::Ru);
        // Shift+/ types "," in Russian and "?" in English.
        let fix = e.sign(Sign::Slash, true, Some(Lang::Ru)).unwrap();
        assert_eq!(fix.text, "the?");

        let mut e = engine();
        type_keys(&mut e, "hello", Lang::En);
        assert_eq!(e.sign(Sign::Slash, true, Some(Lang::En)), None);
    }

    #[test]
    fn a_word_lost_to_a_focus_change_goes_on() {
        let mut e = engine();
        type_keys(&mut e, "rf", Lang::En);
        e.reset();
        assert!(e.continue_word("Скажи rf").is_some());
        type_keys(&mut e, "r", Lang::En);
        assert_eq!(e.end_word(Some(Lang::En)).unwrap().text, "как");

        // A key typed before the app answered joins the word.
        let mut e = engine();
        type_keys(&mut e, "rf", Lang::En);
        e.reset();
        type_keys(&mut e, "r", Lang::En);
        assert!(e.continue_word("Скажи rfr").is_some());
        assert_eq!(e.end_word(Some(Lang::En)).unwrap().text, "как");

        // Another word on screen: the letters typed onto it stay as typed.
        let mut e = engine();
        type_keys(&mut e, "rf", Lang::En);
        e.reset();
        assert_eq!(e.continue_word("Windows"), Some((7, Lang::En)));
        type_keys(&mut e, "r", Lang::En);
        assert_eq!(e.end_word(Some(Lang::En)), None);

        // A longer word holding the lost one is another word.
        let mut e = engine();
        type_keys(&mut e, "rf", Lang::En);
        e.reset();
        e.continue_word("barf");
        type_keys(&mut e, "r", Lang::En);
        assert_eq!(e.end_word(Some(Lang::En)), None);
    }

    #[test]
    fn convert_adds_a_short_word_to_fix_words() {
        let mut e = engine();
        assert_eq!(type_word(&mut e, "c", Lang::En), None);
        assert_eq!(e.convert(Some(Lang::En)).unwrap().text, "с");
        assert!(e.fix_words.contains("c") && e.take_lists_changed());
        assert!(type_word(&mut e, "c", Lang::En).is_some());

        // A longer word converted by hand joins no list.
        let mut e = engine();
        type_word(&mut e, "hello", Lang::En);
        e.convert(Some(Lang::En)).unwrap();
        assert!(e.fix_words.is_empty() && !e.take_lists_changed());
    }

    #[test]
    fn backspace_right_after_a_fix_keeps_the_word() {
        let mut e = engine();
        type_word(&mut e, "ytn", Lang::En).unwrap();
        e.backspace(true);
        assert!(e.keep_words.contains("ytn") && e.take_lists_changed());
        e.reset();
        assert_eq!(type_word(&mut e, "ytn", Lang::En), None);
    }

    #[test]
    fn ctrl_z_right_after_a_fix_keeps_the_word() {
        let mut e = engine();
        e.fix_words.insert("z".to_owned());
        type_word(&mut e, "z", Lang::En).unwrap();
        e.reject();
        e.reset();
        assert!(e.keep_words.contains("z") && !e.fix_words.contains("z"));
        assert_eq!(type_word(&mut e, "z", Lang::En), None);
    }

    #[test]
    fn ctrl_z_after_a_focus_change_still_keeps_the_word() {
        let mut e = engine();
        type_word(&mut e, "ytn", Lang::En).unwrap();
        e.reset();
        assert!(e.reject());
        assert!(e.keep_words.contains("ytn"));

        // A switch while typed, then a focus change drops the word before Ctrl+Z.
        let mut e = engine();
        for s in layout::strokes_for("ghbd", Lang::En).unwrap() {
            e.key(s, Some(Lang::En));
        }
        e.reset();
        assert!(e.reject());
        assert!(e.keep_words.contains("ghbd"));

        // Another window: its Ctrl+Z undoes something else.
        let mut e = engine();
        type_word(&mut e, "ytn", Lang::En).unwrap();
        e.forget_fix();
        assert!(!e.reject() && e.keep_words.is_empty());
    }

    #[test]
    fn backspace_later_keeps_nothing() {
        let mut e = engine();
        type_word(&mut e, "ytn", Lang::En).unwrap();
        e.end_word(Some(Lang::Ru));
        e.backspace(true);
        let mut e2 = engine();
        type_word(&mut e2, "ghbdtn", Lang::En).unwrap();
        e2.key(
            layout::strokes_for("а", Lang::Ru).unwrap()[0],
            Some(Lang::Ru),
        );
        e2.backspace(false);
        assert!(e.keep_words.is_empty() && e2.keep_words.is_empty());
    }

    #[test]
    fn backspace_right_after_a_switch_while_typed_keeps_the_whole_word() {
        let mut e = engine();
        let mut current = Lang::En;
        for s in layout::strokes_for("ghbd", Lang::En).unwrap() {
            if let Some(fix) = e.key(s, Some(current)) {
                current = fix.switch_to;
            }
        }
        e.backspace(false);
        // The keys of «д» and «т», then Space.
        for s in layout::strokes_for("дт", Lang::Ru).unwrap() {
            assert_eq!(e.key(s, Some(current)), None);
        }
        assert_eq!(e.end_word(Some(current)), None);
        assert!(e.keep_words.contains("ghbln"), "{:?}", e.keep_words);
    }

    #[test]
    fn keeps_short_words() {
        for (word, lang) in [
            ("a", Lang::En),
            ("i", Lang::En),
            ("is", Lang::En),
            ("the", Lang::En),
            ("я", Lang::Ru),
            ("в", Lang::Ru),
            ("не", Lang::Ru),
            ("как", Lang::Ru),
            ("x", Lang::En),
        ] {
            assert_eq!(fixed(word, lang), None, "{word}");
        }
    }

    #[test]
    fn words_with_digits() {
        assert_eq!(fixed("ьз3", Lang::Ru).as_deref(), Some("mp3"));
        assert_eq!(fixed("зы4", Lang::Ru).as_deref(), Some("ps4"));
        for (word, lang) in [("mp3", Lang::En), ("2026", Lang::En), ("2026", Lang::Ru)] {
            assert_eq!(fixed(word, lang), None, "{word}");
        }
    }

    #[test]
    fn switches_while_typed() {
        let mut e = engine();
        let strokes = layout::strokes_for("ghbdtn", Lang::En).unwrap();
        let fixes: Vec<_> = strokes
            .iter()
            .map(|&s| e.key(s, Some(Lang::En)).map(|f| (f.erase, f.text)))
            .collect();
        assert_eq!(fixes[..3], [None, None, None]);
        assert_eq!(fixes[3], Some((3, "прив".to_owned())));
        assert_eq!(fixes[4..], [None, None]);
        assert_eq!(e.end_word(Some(Lang::Ru)), None);
    }

    #[test]
    fn a_word_ended_in_a_third_layout_leaves_no_switch_behind() {
        let mut e = engine();
        for s in layout::strokes_for("ghbd", Lang::En).unwrap() {
            e.key(s, Some(Lang::En));
        }
        // Alt+Shift went on to a third layout, such as Ukrainian, before Space.
        assert_eq!(e.end_word(None), None);
        assert!(e.undo().is_none());
        assert!(type_word(&mut e, "ghbdtn", Lang::En).is_some());
    }

    #[test]
    fn waits_on_punctuation_and_known_starts() {
        let mut e = engine();
        for s in layout::strokes_for("hello,", Lang::En).unwrap() {
            assert_eq!(e.key(s, Some(Lang::En)), None);
        }
    }

    #[test]
    fn undo_after_a_switch_while_typed() {
        let mut e = engine();
        for _ in 0..UNDOS_TO_KEEP {
            assert!(type_word(&mut e, "ghbdtn", Lang::En).is_some());
            let undo = e.undo().unwrap();
            assert_eq!(undo.text, "ghbdtn");
            assert_eq!(undo.erase, 7);
            assert_eq!(undo.switch_to, Lang::En);
        }
        for s in layout::strokes_for("ghbdtn", Lang::En).unwrap() {
            assert_eq!(e.key(s, Some(Lang::En)), None);
        }
    }

    #[test]
    fn undo_puts_the_word_back() {
        let mut e = engine();
        type_word(&mut e, "ghbdtn", Lang::En).unwrap();
        let undo = e.undo().unwrap();
        assert_eq!(undo.text, "ghbdtn");
        assert_eq!(undo.erase, 7);
        assert_eq!(undo.switch_to, Lang::En);
        assert!(e.keep_words.is_empty());
    }

    #[test]
    fn the_second_undo_keeps_the_word() {
        let mut e = engine();
        type_word(&mut e, "ghbdtn", Lang::En).unwrap();
        e.undo().unwrap();
        type_word(&mut e, "ghbdtn", Lang::En).unwrap();
        e.undo().unwrap();
        assert!(e.keep_words.contains("ghbdtn"));
        assert_eq!(type_word(&mut e, "ghbdtn", Lang::En), None);
    }

    #[test]
    fn undos_of_different_words_add_up_apart() {
        let mut e = engine();
        type_word(&mut e, "ghbdtn", Lang::En).unwrap();
        e.undo().unwrap();
        type_word(&mut e, "hf,jnf", Lang::En).unwrap();
        e.undo().unwrap();
        assert!(e.keep_words.is_empty());
        assert!(type_word(&mut e, "ghbdtn", Lang::En).is_some());
    }

    #[test]
    fn convert_turns_the_word_being_typed() {
        let mut e = engine();
        for s in layout::strokes_for("ghb", Lang::En).unwrap() {
            assert_eq!(e.key(s, Some(Lang::En)), None);
        }
        let fix = e.convert(Some(Lang::En)).unwrap();
        assert_eq!(fix.text, "при");
        assert_eq!(fix.erase, 3);
        assert!(!fix.retype_end);
    }

    #[test]
    fn convert_turns_the_last_word() {
        let mut e = engine();
        assert_eq!(type_word(&mut e, "hello", Lang::En), None);
        let fix = e.convert(Some(Lang::En)).unwrap();
        assert_eq!(fix.text, "руддщ");
        assert_eq!(fix.erase, 6);
        assert!(fix.retype_end);
    }

    /// Types `added` in `lang` onto the word before the caret, then Space. Returns the fixes.
    fn go_on(e: &mut Engine, added: &str, lang: Lang) -> Vec<Fix> {
        let mut current = lang;
        let mut fixes = Vec::new();
        for s in layout::strokes_for(added, lang).unwrap() {
            if let Some(fix) = e.key(s, Some(current)) {
                current = fix.switch_to;
                fixes.push(fix);
            }
        }
        fixes.extend(e.end_word(Some(current)));
        fixes
    }

    #[test]
    fn keys_in_the_word_layout_stay() {
        let mut e = engine();
        assert_eq!(e.continue_word("Скажи при"), Some((3, Lang::Ru)));
        assert_eq!(go_on(&mut e, "ятно", Lang::Ru), []);
        assert_eq!(e.continue_word("test"), Some((4, Lang::En)));
        assert_eq!(go_on(&mut e, "ing", Lang::En), []);
    }

    #[test]
    fn keys_in_the_other_layout_stay_on_a_word_on_screen() {
        let mut e = engine();
        e.continue_word("привет");
        assert_eq!(go_on(&mut e, "cndbt", Lang::En), []);
        e.continue_word("hel");
        assert_eq!(go_on(&mut e, "дщ", Lang::Ru), []);
    }

    #[test]
    fn a_sign_that_may_end_the_word_waits_for_the_next_key() {
        // «трубка» typed in English: "nhe," may be an English word and its comma.
        let mut e = engine();
        let switched: Vec<bool> = layout::strokes_for("nhe,rf", Lang::En)
            .unwrap()
            .into_iter()
            .map(|s| e.key(s, Some(Lang::En)).is_some())
            .collect();
        assert_eq!(switched, [false, false, false, false, true, false]);
    }

    #[test]
    fn a_mixed_word_stays_as_typed() {
        let mut e = engine();
        e.continue_word("Windows");
        assert_eq!(go_on(&mut e, "ом", Lang::Ru), []);
    }

    #[test]
    fn backspace_after_space_goes_on_with_the_word() {
        let mut e = engine();
        assert_eq!(type_word(&mut e, "работ", Lang::Ru), None);
        e.backspace(true);
        assert_eq!(go_on(&mut e, "f", Lang::En), []);

        // Enter may have sent the word away.
        let mut e = engine();
        type_word(&mut e, "работ", Lang::Ru);
        e.backspace(false);
        assert!(e.buffer.is_empty() && e.word_lang.is_none());
    }

    #[test]
    fn backspace_after_a_second_space_starts_a_new_word() {
        let mut e = engine();
        assert!(type_word(&mut e, "ytn", Lang::En).is_some());
        // A second Space, then Backspace takes it back.
        assert_eq!(e.end_word(Some(Lang::Ru)), None);
        e.backspace(true);
        assert_eq!(go_on(&mut e, "hello", Lang::En), []);
    }

    #[test]
    fn backspace_into_the_old_word_lets_it_go() {
        let mut e = engine();
        e.continue_word("ab");
        for _ in 0..3 {
            e.backspace(true);
        }
        assert!(e.buffer.is_empty() && e.word_lang.is_none());
    }
}
