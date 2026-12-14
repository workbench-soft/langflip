use super::*;

#[test]
fn malformed_startup_is_paused_and_cannot_silently_save() {
    let file = TempFile::new("paused-invalid.toml");
    std::fs::write(&file.0, "enabled = [").unwrap();
    let mut settings = Settings::load_from(&file.0);
    assert!(!settings.enabled);
    assert!(settings.issue.is_some());
    settings.enabled = true;
    assert!(!settings.save_to(&file.0));
    assert!(!settings.enabled);
    assert_eq!(std::fs::read_to_string(&file.0).unwrap(), "enabled = [");
}

#[test]
fn a_bad_reload_preserves_exclusions_and_recovers_after_repair() {
    let file = TempFile::new("recover-invalid.toml");
    std::fs::write(&file.0, "enabled = true\nexcluded_apps = [\"editor.exe\"]").unwrap();
    let mut settings = Settings::load_from(&file.0);
    std::fs::write(&file.0, "enabled = [").unwrap();
    settings.mtime = None;
    assert!(settings.reload_from(&file.0));
    assert!(!settings.enabled);
    assert!(settings.is_excluded("editor.exe"));
    assert!(settings.issue.is_some());
    std::fs::write(&file.0, "enabled = true\nexcluded_apps = [\"editor.exe\"]").unwrap();
    settings.mtime = None;
    assert!(settings.reload_from(&file.0));
    assert!(settings.enabled);
    assert!(settings.issue.is_none());
}

#[test]
fn stale_writes_refuse_to_replace_external_edits() {
    let file = TempFile::new("changed-elsewhere.toml");
    let mut settings = Settings::load_from(&file.0);
    std::fs::write(&file.0, "enabled = false\n").unwrap();
    let edit = std::fs::File::options().write(true).open(&file.0).unwrap();
    edit.set_modified(SystemTime::now() + std::time::Duration::from_secs(10))
        .unwrap();
    assert!(!settings.save_to(&file.0));
    assert_eq!(
        std::fs::read_to_string(&file.0).unwrap(),
        "enabled = false\n"
    );
}

#[test]
fn a_preserved_timestamp_cannot_hide_an_external_edit_from_save() {
    let file = TempFile::new("same-time.toml");
    let mut settings = Settings::load_from(&file.0);
    let before = settings.mtime.unwrap();
    std::fs::write(&file.0, "enabled = false\n").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&file.0)
        .unwrap()
        .set_modified(before)
        .unwrap();
    assert!(!settings.save_to(&file.0));
    assert_eq!(
        std::fs::read_to_string(&file.0).unwrap(),
        "enabled = false\n"
    );
}

#[test]
fn a_failed_atomic_write_keeps_the_original_and_reports_failure() {
    let file = TempFile::new("failed-write.toml");
    let mut settings = Settings::load_from(&file.0);
    let original = std::fs::read(&file.0).unwrap();
    let blocked = file.0.with_extension("toml.tmp");
    std::fs::create_dir(&blocked).unwrap();
    settings.keep_words = vec!["draftword".into()];
    assert!(!settings.save_to(&file.0));
    assert!(settings.issue.is_some());
    assert_eq!(std::fs::read(&file.0).unwrap(), original);
    std::fs::remove_dir(blocked).unwrap();
}

#[test]
fn a_disappearing_file_during_reload_is_not_recreated() {
    let file = TempFile::new("disappearing-reload.toml");
    std::fs::write(&file.0, "enabled = true\nexcluded_apps = [\"editor.exe\"]").unwrap();
    let mut settings = Settings::load_from(&file.0);
    std::fs::remove_file(&file.0).unwrap();
    settings.reload_existing(&file.0);
    assert!(!file.0.exists());
    assert!(!settings.enabled);
    assert!(settings.read_only);
    assert!(settings.is_excluded("editor.exe"));
}
