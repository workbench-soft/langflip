use super::{Settings, file_version, fingerprint, modified, path, report};
use std::path::Path;
use std::sync::Mutex;

static WRITING: Mutex<()> = Mutex::new(());

impl Settings {
    /// True only after the replacement succeeds. A refusal is visible through `issue`.
    pub fn save(&mut self) -> bool {
        self.save_to(&path())
    }

    pub(crate) fn save_to(&mut self, path: &Path) -> bool {
        let _guard = WRITING.lock().unwrap_or_else(|error| error.into_inner());
        if self.read_only {
            self.enabled = false;
            self.issue
                .get_or_insert_with(|| "Settings are not writable. Repair the file first.".into());
            return false;
        }
        if modified(path) != self.mtime || file_version(path) != self.version {
            self.enabled = false;
            self.issue = Some("Settings changed in another editor. Reload before saving.".into());
            return false;
        }
        let temp = path.with_extension("toml.tmp");
        let write = || -> Result<u64, String> {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            let text =
                toml::to_string_pretty(self).map_err(|_| "Cannot encode settings".to_string())?;
            std::fs::write(&temp, &text)
                .and_then(|()| std::fs::rename(&temp, path))
                .map_err(|e| e.to_string())?;
            Ok(fingerprint(text.as_bytes()))
        };
        match write() {
            Ok(version) => {
                self.version = Some(version);
                self.mtime = modified(path);
                self.issue = None;
                true
            }
            Err(error) => {
                let _ = std::fs::remove_file(&temp);
                self.enabled = false;
                self.issue = Some(format!("Cannot save settings: {error}"));
                report(format_args!("cannot save settings: {error}"));
                false
            }
        }
    }
}
