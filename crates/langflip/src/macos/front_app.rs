use super::*;

/// A new app in front clears the word and rereads its exclusion.
pub(super) fn front_app_check(s: &mut State) {
    let Some(app) = NSWorkspace::sharedWorkspace().frontmostApplication() else {
        return;
    };
    let pid = app.processIdentifier();
    if pid == s.front_pid {
        return;
    }
    s.front_pid = pid;
    s.engine.reset();
    s.engine.forget_fix();
    reload_settings(s);
    let name = app
        .localizedName()
        .map(|n| n.to_string())
        .unwrap_or_default();
    s.skip_app = s.settings.is_excluded(&name);
}
