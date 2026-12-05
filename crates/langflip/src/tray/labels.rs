use super::*;

/// The state, then the layout on a line of its own, so a screen reader hears what the icon shows.
pub(super) fn tooltip(on: bool, lang: Option<Lang>, locale: &str) -> String {
    let state = if on {
        t!("tooltip.on", locale = locale)
    } else {
        t!("tooltip.off", locale = locale)
    };
    let code = match lang {
        Some(Lang::En) => "EN",
        Some(Lang::Ru) => "RU",
        None => return state.into_owned(),
    };
    let layout = t!("tooltip.layout", locale = locale, layout = code);
    format!("{state}\n{layout}")
}
