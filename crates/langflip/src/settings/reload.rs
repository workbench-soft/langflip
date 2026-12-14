use super::{Settings, path, report};
use std::path::Path;
use std::time::SystemTime;

pub(super) fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|value| value.modified())
        .ok()
}

impl Settings {
    pub fn reload(&mut self) -> bool {
        self.reload_from(&path())
    }

    pub(super) fn reload_from(&mut self, path: &Path) -> bool {
        let mtime = modified(path);
        if mtime == self.mtime {
            return false;
        }
        if let Err(error) = std::fs::File::open(path) {
            if error.kind() != std::io::ErrorKind::NotFound {
                report(format_args!("cannot read settings yet: {error}"));
                return false;
            }
            self.enabled = false;
            self.read_only = true;
            self.issue = Some("Settings file is missing. Open Settings to repair it.".into());
            self.mtime = None;
            self.version = None;
            return true;
        }
        self.reload_existing(path);
        true
    }

    pub(super) fn reload_existing(&mut self, path: &Path) {
        let next = Self::load_existing_from(path);
        if next.read_only {
            // Preserve known exclusions and word lists, but pause until the invalid file is repaired.
            self.enabled = false;
            self.read_only = true;
            self.issue = next.issue;
            self.mtime = next.mtime;
            self.version = next.version;
        } else {
            *self = next;
        }
    }
}
