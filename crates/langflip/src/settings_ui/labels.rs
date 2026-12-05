use std::collections::BTreeMap;

pub(super) fn all(locale: &str) -> BTreeMap<&'static str, String> {
    [
        "title",
        "intro",
        "preferences",
        "enabled",
        "language",
        "system",
        "apps",
        "appsHelp",
        "keep",
        "wordsHelp",
        "fix",
        "save",
        "reload",
        "advanced",
        "privacy",
        "permissions",
        "permissionHelp",
        "accessibility",
        "monitoring",
        "check",
        "accessReady",
        "accessAccessibility",
        "accessMonitoring",
        "accessWaiting",
        "accessMissing",
        "loading",
        "loaded",
        "unsaved",
        "saving",
        "saved",
        "opened",
        "discard",
        "repair",
        "changed",
        "invalid",
        "saveFailed",
        "openFailed",
        "request",
        "unconfirmed",
    ]
    .into_iter()
    .map(|key| {
        let full = format!("settings.{key}");
        (
            key,
            rust_i18n::t!(full.as_str(), locale = locale).into_owned(),
        )
    })
    .collect()
}
