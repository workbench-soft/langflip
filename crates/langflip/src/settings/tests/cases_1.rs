use super::*;

#[test]
fn keeps_a_file_it_cannot_read() {
    let file = TempFile::new("broken.toml");
    let path = &file.0;
    let text = "keep_words = [\"ghbdtn\"]
excluded_apps = [\"wow.exe\"
";
    std::fs::write(path, text).unwrap();
    let mut settings = Settings::load_from(path);
    assert!(settings.keep_words.is_empty());
    settings.enabled = false;
    settings.keep_words.push("руддщ".to_owned());
    settings.save_to(path);
    assert_eq!(std::fs::read_to_string(path).unwrap(), text);
}

#[test]
fn keeps_a_file_that_is_not_utf8() {
    let file = TempFile::new("cp1251.toml");
    let path = &file.0;
    // An editor that saved the Russian word 'руддщ' in Windows-1251.
    let bytes = b"keep_words = [\"\xf0\xf3\xe4\xe4\xf9\"]\n";
    std::fs::write(path, bytes).unwrap();
    let mut settings = Settings::load_from(path);
    settings.enabled = false;
    settings.save_to(path);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn writes_the_defaults_when_there_is_no_file() {
    let file = TempFile::new("missing.toml");
    let path = &file.0;
    let _ = std::fs::remove_file(path);
    Settings::load_from(path);
    assert!(path.exists());
}

#[test]
fn names_the_broken_line_without_its_words() {
    let text = "keep_words = [\"ghbdtn\"]
excluded_apps = [\"wow.exe\" \"x\"]
";
    let err = toml::from_str::<Settings>(text).err().unwrap();
    let problem = problem(text, &err);
    assert!(problem.starts_with("line 2, "), "{problem}");
    assert!(
        !problem.contains("ghbdtn") && !problem.contains("wow.exe"),
        "{problem}"
    );
}

#[test]
fn names_a_wrong_type_without_its_word() {
    for text in ["keep_words = \"ghbdtn\"\n", "enabled = \"ghbdtn\"\n"] {
        let err = toml::from_str::<Settings>(text).err().unwrap();
        let problem = problem(text, &err);
        assert!(problem.starts_with("line 1, "), "{problem}");
        assert!(!problem.contains("ghbdtn"), "{problem}");
    }
}

#[test]
fn saves_and_reads_back() {
    let file = TempFile::new("saved.toml");
    let path = &file.0;
    let mut settings = Settings {
        enabled: false,
        keep_words: vec!["руддщ".to_owned()],
        language: Some("de".to_owned()),
        ..Settings::default()
    };
    settings.save_to(path);
    settings.keep_words.push("ghbdtn".to_owned());
    settings.save_to(path);
    let read = Settings::load_from(path);
    assert!(!read.enabled);
    assert_eq!(read.keep_words, ["руддщ", "ghbdtn"]);
    assert_eq!(read.language.as_deref(), Some("de"));
    assert!(!path.with_extension("toml.tmp").exists());
}
