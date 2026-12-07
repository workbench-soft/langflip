//! Starts only the settings server against an explicit disposable configuration.
pub fn requested() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--settings-preview")) {
        return false;
    }
    let Some(path) = args.next().filter(|_| args.next().is_none()) else {
        eprintln!("Usage: langflip --settings-preview PATH_TO_TEST_SETTINGS.toml");
        std::process::exit(2);
    };
    let path = std::path::PathBuf::from(path);
    if !path.is_file() {
        eprintln!("Settings preview needs an existing disposable settings file.");
        std::process::exit(2);
    }
    match super::start(path) {
        Ok(url) => println!("{url}"),
        Err(error) => {
            eprintln!("Cannot start settings preview: {error}");
            std::process::exit(1);
        }
    }
    loop {
        std::thread::park();
    }
}
