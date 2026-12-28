use super::*;

mod focus_recovery;
mod short_words;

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

/// Types the keys of `word` in `lang` with no end key.
fn type_keys(e: &mut Engine, word: &str, lang: Lang) {
    for s in layout::strokes_for(word, lang).unwrap() {
        assert_eq!(e.key(s, Some(lang)), None, "{word}");
    }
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

mod correction;
mod deletion;
mod editing;
mod focus;
mod resume;
mod reversal;
mod switching;
