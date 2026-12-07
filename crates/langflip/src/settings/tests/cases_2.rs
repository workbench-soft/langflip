use super::*;

#[test]
#[cfg(windows)]
fn keeps_its_words_while_an_editor_locks_the_file() {
    use std::os::windows::fs::OpenOptionsExt;
    let file = TempFile::new("locked.toml");
    let path = &file.0;
    std::fs::write(
        path,
        "keep_words = [\"ghbdtn\"]
",
    )
    .unwrap();
    let mut settings = Settings::load_from(path);
    let later = SystemTime::now() + std::time::Duration::from_secs(10);
    let edit = std::fs::File::options().write(true).open(path).unwrap();
    edit.set_modified(later).unwrap();
    drop(edit);
    // No sharing: the next open fails as it does while an editor saves.
    let lock = std::fs::File::options()
        .read(true)
        .share_mode(0)
        .open(path)
        .unwrap();
    assert!(!settings.reload_from(path));
    assert_eq!(settings.keep_words, ["ghbdtn"]);
    drop(lock);
    assert!(settings.reload_from(path));
}

#[test]
fn reloads_an_edit_by_hand_only() {
    let file = TempFile::new("edited.toml");
    let path = &file.0;
    let mut settings = Settings::load_from(path);
    settings.enabled = false;
    settings.save_to(path);
    assert!(!settings.reload_from(path));
    std::fs::write(
        path,
        "enabled = true
",
    )
    .unwrap();
    // A later time than the save, however coarse the file system clock.
    let later = SystemTime::now() + std::time::Duration::from_secs(10);
    let edited = std::fs::File::options().write(true).open(path).unwrap();
    edited.set_modified(later).unwrap();
    assert!(settings.reload_from(path));
    assert!(settings.enabled);
    assert!(!settings.reload_from(path));
}
