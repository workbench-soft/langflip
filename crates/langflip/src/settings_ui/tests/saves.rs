use super::*;

#[test]
fn saves_valid_fields_and_refuses_a_stale_draft() {
    let fixture = Fixture::new();
    let snapshot = document::read(&fixture.0);
    let mut values = snapshot["values"].clone();
    values["enabled"] = false.into();
    values["excluded_apps"] = serde_json::json!(["Editor.exe"]);
    let change = serde_json::json!({"revision": snapshot["revision"], "values": values});
    assert_eq!(fixture.request("POST", "api", change.clone()).status, 200);
    let settings = crate::settings::Settings::load_from(&fixture.0.path);
    assert!(!settings.enabled);
    assert!(settings.is_excluded("editor.exe"));
    assert_eq!(fixture.request("POST", "api", change).status, 409);
    assert!(!crate::settings::Settings::load_from(&fixture.0.path).enabled);
}

#[test]
fn invalid_fields_and_corrupt_files_keep_original_bytes() {
    let fixture = Fixture::new();
    let snapshot = document::read(&fixture.0);
    let original = std::fs::read(&fixture.0.path).unwrap();
    let mut values = snapshot["values"].clone();
    values["language"] = "unsupported".into();
    let change = serde_json::json!({"revision": snapshot["revision"], "values": values});
    assert_eq!(fixture.request("POST", "api", change).status, 400);
    assert_eq!(std::fs::read(&fixture.0.path).unwrap(), original);
    std::fs::write(&fixture.0.path, "enabled = [").unwrap();
    let broken = document::read(&fixture.0);
    assert_eq!(broken["writable"], false);
    let change = serde_json::json!({"revision": broken["revision"], "values": snapshot["values"]});
    assert_eq!(fixture.request("POST", "api", change).status, 409);
    assert_eq!(
        std::fs::read_to_string(&fixture.0.path).unwrap(),
        "enabled = ["
    );
    std::fs::write(&fixture.0.path, "enabled = false\n").unwrap();
    assert_eq!(document::read(&fixture.0)["writable"], true);
}

#[test]
fn every_settings_string_has_all_nine_languages() {
    let mut count = 0;
    for line in include_str!("../../../locales/settings.yml").lines() {
        if line.starts_with("settings.") {
            count += 1;
        }
    }
    assert_eq!(count, labels::all("en").len());
    for (language, _) in crate::language::LANGUAGES {
        let entries = include_str!("../../../locales/settings.yml")
            .lines()
            .filter(|line| line.starts_with(&format!("  {language}: ")))
            .count();
        assert_eq!(entries, count, "{language}");
        assert_ne!(labels::all(language)["title"], "settings.title");
    }
}

#[test]
fn reading_a_deleted_file_does_not_create_defaults() {
    let fixture = Fixture::new();
    std::fs::remove_file(&fixture.0.path).unwrap();
    assert_eq!(document::read(&fixture.0)["writable"], false);
    assert!(!fixture.0.path.exists());
}
