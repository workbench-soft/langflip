use super::{Context, labels, platform};
use crate::settings::Settings;

pub(super) fn revision(path: &std::path::Path) -> Result<String, ()> {
    crate::settings::file_version(path)
        .map(|version| format!("{version:016x}"))
        .ok_or(())
}
pub(super) fn read(context: &Context) -> serde_json::Value {
    let settings = Settings::load_existing_from(&context.path);
    let locale = crate::language::chosen(settings.language.as_deref())
        .unwrap_or_else(|| crate::language::menu_language(sys_locale::get_locale().as_deref()));
    serde_json::json!({
        "values": settings,
        "revision": revision(&context.path).unwrap_or_default(),
        "issue": settings.issue,
        "writable": settings.writable(),
        "permissions": platform::permissions(),
        "labels": labels::all(locale),
        "languages": crate::language::LANGUAGES,
        "locale": locale,
    })
}
