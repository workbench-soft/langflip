//! The settings file: `settings.toml` in the per-user app data folder.

use std::path::PathBuf;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Fixing on or off. The tray menu flips it.
    pub enabled: bool,
    /// Executable names Langflip leaves alone, compared without case: `wow.exe`, `Terminal`.
    pub excluded_apps: Vec<String>,
    /// Words to leave as typed. The second Undo of a word adds it, and so do Backspace and
    /// Ctrl+Z right after a fix.
    pub keep_words: Vec<String>,
    /// Words of 1 or 2 keys to fix. Shift+Pause on such a word adds it.
    pub fix_words: Vec<String>,
    /// The menu language, such as `de`. None follows the system language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The file didn't parse. Saving would replace the person's text with the defaults.
    #[serde(skip)]
    read_only: bool,
    /// A redacted, user-visible reason automatic correction is paused.
    #[serde(skip)]
    pub issue: Option<String>,
    /// When the file changed as this copy last read or saved it, so an edit by hand gets picked up.
    #[serde(skip)]
    mtime: Option<SystemTime>,
    #[serde(skip)]
    version: Option<u64>,
}

impl Settings {
    pub(crate) fn writable(&self) -> bool {
        !self.read_only && self.issue.is_none()
    }
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            enabled: true,
            excluded_apps: Vec::new(),
            keep_words: Vec::new(),
            fix_words: Vec::new(),
            language: None,
            read_only: false,
            issue: None,
            mtime: None,
            version: None,
        }
    }
}

pub fn path() -> PathBuf {
    #[cfg(windows)]
    let base = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default());
    #[cfg(not(windows))]
    let base = PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("Library/Application Support");
    base.join("Langflip").join("settings.toml")
}

mod lists;
mod privacy;
mod read;
mod reload;
mod version;
mod write;
use privacy::{problem, report};
use reload::modified;
pub(crate) use version::file_version;
use version::fingerprint;
#[cfg(test)]
mod tests;
