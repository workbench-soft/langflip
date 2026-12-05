use super::*;
use langflip_core::Model;
use std::collections::HashSet;

/// A fresh state on this test's thread, with no tray.
pub(super) fn start() {
    let model = Model::from_bytes(include_bytes!("../../../../model/langflip.model")).unwrap();
    let engine = Engine::new(model, HashSet::new(), HashSet::new());
    STATE.with(|s| *s.borrow_mut() = Some(State::new(engine, Settings::default(), None)));
}

/// True when the engine holds keys of a word being typed.
pub(super) fn word_in_progress() -> bool {
    with_state(|s| s.engine.convert(Some(Lang::En)).is_some()).unwrap()
}
mod cases_1;
mod cases_2;
mod cases_3;
