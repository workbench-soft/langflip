use super::*;

/// Sends the tray switch once its window is in front.
///
/// Windows hands the front over a moment after `SetForegroundWindow`. A window asked to switch
/// before then switches alone, and takes the shared layout back at the next focus change.
pub(super) fn finish_switch() {
    let ready = with_state(|s| {
        let w = s.switch.as_mut()?;
        w.ticks += 1;
        let front = unsafe { GetForegroundWindow() } == w.window;
        if !front && w.ticks < SWITCH_TICKS {
            return None;
        }
        debug(format_args!(
            "tray switch after {} ticks, in front {front}",
            w.ticks
        ));
        let w = s.switch.take()?;
        let _ = unsafe { KillTimer(None, w.timer) };
        Some((w.window, w.to))
    });
    if let Some((window, to)) = ready.flatten() {
        unsafe { switch_layout(window, to) };
    }
}
