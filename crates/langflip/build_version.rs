// Cargo requires three numeric components. Pack the month and day into the middle one.
pub fn display(version: &str) -> String {
    let parts: Vec<_> = version.split('.').collect();
    let [year, date, sequence] = parts.as_slice() else {
        panic!("Expected YYYY.MMDD.N Cargo version");
    };
    let year: u16 = year.parse().expect("version year");
    let date: u16 = date.parse().expect("version month and day");
    let sequence: u16 = sequence.parse().expect("version sequence");
    let month = date / 100;
    let day = date % 100;
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    assert!(
        (2000..=9999).contains(&year) && (1..=days).contains(&day),
        "Invalid calendar version"
    );
    format!("{year:04}.{month:02}.{day:02}.{sequence}")
}

pub fn manifest_with_version(source: &str, version: &str) -> String {
    source.replace("version=\"APP_VERSION\"", &format!("version=\"{version}\""))
}
