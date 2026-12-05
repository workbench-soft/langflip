use crate::settings::Settings;

pub(super) fn valid(settings: &Settings) -> bool {
    let language = settings.language.as_deref();
    if language.is_some() && crate::language::chosen(language).is_none() {
        return false;
    }
    for list in [
        &settings.excluded_apps,
        &settings.keep_words,
        &settings.fix_words,
    ] {
        if list.len() > 1000 {
            return false;
        }
        if list.iter().any(|entry| {
            entry.trim().is_empty() || entry.len() > 260 || entry.chars().any(char::is_control)
        }) {
            return false;
        }
    }
    true
}
