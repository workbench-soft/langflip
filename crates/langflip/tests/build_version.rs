#[path = "../build_version.rs"]
mod build_version;

#[test]
fn displays_android_style_dates_from_cargo() {
    assert_eq!(build_version::display("2026.1215.1"), "2026.12.15.1");
    assert_eq!(build_version::display("2026.103.0"), "2026.01.03.0");
    assert_eq!(build_version::display("2028.229.12"), "2028.02.29.12");
}

#[test]
#[should_panic(expected = "Invalid calendar version")]
fn refuses_legacy_package_versions() {
    build_version::display("0.1.0");
}

#[test]
#[should_panic(expected = "Invalid calendar version")]
fn refuses_invalid_dates() {
    build_version::display("2026.229.1");
}

#[test]
fn windows_manifest_identity_uses_the_calendar_version() {
    let manifest = build_version::manifest_with_version(
        r#"<assemblyIdentity version="APP_VERSION"/>"#,
        "2026.12.15.4",
    );
    assert_eq!(manifest, r#"<assemblyIdentity version="2026.12.15.4"/>"#);
}
