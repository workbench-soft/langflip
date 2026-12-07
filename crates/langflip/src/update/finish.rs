//! The end of an update: start the new copy, or tell the person what happened.

use std::path::PathBuf;

use rust_i18n::t;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Controls::{TD_INFORMATION_ICON, TD_WARNING_ICON};
use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};

use crate::dialog;

/// The swapped exe to start, or why the update stopped before the swap.
pub(super) type Installed = Result<PathBuf, Box<dyn std::error::Error>>;

/// A failure before the swap leaves the old exe in place. After the swap the new one is on disk,
/// so a failed start only waits for the next sign-in.
pub(super) fn finish(installed: Installed, version: &str, main_thread: u32) {
    let exe = match installed {
        Ok(exe) => exe,
        Err(e) => {
            crate::log::write(format_args!("update to {version} failed: {e}"));
            dialog::show(&t!("update.failed"), "", &[], TD_WARNING_ICON);
            return;
        }
    };
    match std::process::Command::new(exe).arg("--updated").spawn() {
        Ok(_) => {
            crate::log::write(format_args!("updated to {version}, restarting"));
            // The new copy waits for this one to quit and drop its mutex.
            let _ = unsafe { PostThreadMessageW(main_thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        }
        Err(e) => {
            crate::log::write(format_args!(
                "updated to {version}, the restart failed: {e}"
            ));
            let text = t!("update.restart", version = version);
            dialog::show(&text, "", &[], TD_INFORMATION_ICON);
        }
    }
}
