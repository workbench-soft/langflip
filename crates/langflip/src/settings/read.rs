use super::{Settings, fingerprint, modified, path, problem, report};
use std::path::Path;

impl Settings {
    pub fn load_first() -> (Settings, bool) {
        let first = !path().exists();
        (Self::load_from(&path()), first)
    }

    pub(crate) fn load_from(path: &Path) -> Settings {
        Self::read_from(path, true)
    }

    pub(crate) fn load_existing_from(path: &Path) -> Settings {
        Self::read_from(path, false)
    }

    fn read_from(path: &Path, create: bool) -> Settings {
        let mut version = None;
        let result = match std::fs::read_to_string(path) {
            Ok(text) => {
                version = Some(fingerprint(text.as_bytes()));
                toml::from_str(&text).map_err(|err| problem(&text, &err))
            }
            Err(err) if create && err.kind() == std::io::ErrorKind::NotFound => {
                let mut settings = Self::default();
                settings.save_to(path);
                return settings;
            }
            Err(err) => Err(format!("Cannot read settings: {err}")),
        };
        let mut settings = result.unwrap_or_else(|issue| {
            report(format_args!("settings need attention: {issue}"));
            Settings {
                enabled: false,
                read_only: true,
                issue: Some(issue),
                ..Self::default()
            }
        });
        settings.mtime = modified(path);
        settings.version = version;
        settings
    }
}
