//! Shared production update dialogs, also used by the owned native audit fixture.

use rust_i18n::t;
use windows::Win32::UI::Controls::{TD_INFORMATION_ICON, TD_WARNING_ICON};

use super::megabytes;
use crate::dialog::{self, ID_LATER, ID_UPDATE};

pub(crate) fn prompt(version: &str, bytes: u64) -> i32 {
    let mb = megabytes(bytes, &rust_i18n::locale());
    let buttons = [
        (ID_UPDATE, t!("update.now").into_owned()),
        (ID_LATER, t!("update.later").into_owned()),
    ];
    dialog::show(
        &t!("update.found", version = version),
        &t!("update.details", size = mb),
        &buttons,
        TD_INFORMATION_ICON,
    )
}

pub(crate) fn failed() {
    dialog::show(
        &t!("update.failed"),
        &t!("update.failedDetails"),
        &[],
        TD_WARNING_ICON,
    );
}

pub(crate) fn restart_notice(version: &str) {
    let text = t!("update.restart", version = version);
    dialog::show(
        &text,
        &t!("update.restartDetails"),
        &[],
        TD_INFORMATION_ICON,
    );
}
