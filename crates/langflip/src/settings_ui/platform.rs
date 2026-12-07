use std::path::Path;

pub(super) fn open_file(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    return std::process::Command::new("open")
        .arg("-t")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string());
    #[cfg(not(target_os = "macos"))]
    open(&path.to_string_lossy())
}
#[cfg(windows)]
pub(super) fn open(value: &str) -> Result<(), String> {
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    use windows::core::{PCWSTR, w};
    let wide: Vec<u16> = value.encode_utf16().chain([0]).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err("Cannot open Settings. Check your default browser.".into());
    }
    Ok(())
}
#[cfg(not(windows))]
pub(super) fn open(value: &str) -> Result<(), String> {
    std::process::Command::new("open")
        .arg(value)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
pub(super) fn permission(pane: &str) -> Result<(), String> {
    if cfg!(target_os = "macos") {
        open(&format!(
            "x-apple.systempreferences:com.apple.preference.security?Privacy_{pane}"
        ))
    } else {
        Err("Permissions are managed by macOS.".into())
    }
}
pub(super) fn permissions() -> serde_json::Value {
    #[cfg(target_os = "macos")]
    return crate::macos::permission_status();
    #[cfg(not(target_os = "macos"))]
    serde_json::Value::Null
}
