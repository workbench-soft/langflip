use super::*;

pub(super) fn queue(s: &mut State, fix: Fix, end_vk: Option<u16>) {
    PENDING.set(true);
    PENDING_AT.set(Some(Instant::now()));
    MARKERS.set(MARKERS.get() + 1);
    s.queued = Some((fix, end_vk));
    post(WM_APP_FIX);
}

/// Posts to this thread's message loop. The hooks and the loop share the main thread.
pub(super) fn post(msg: u32) {
    unsafe {
        let _ = PostThreadMessageW(GetCurrentThreadId(), msg, WPARAM(0), LPARAM(0));
    }
}

pub(super) fn key_input(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS, tag: usize) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: tag,
            },
        },
    }
}

pub(super) fn tap(inputs: &mut Vec<INPUT>, vk: u16) {
    // Some apps drop a Backspace without the scan code a physical keyboard sends.
    let scan = unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC) } as u16;
    inputs.push(key_input(vk, scan, KEYBD_EVENT_FLAGS(0), TAG_OWN));
    inputs.push(key_input(vk, scan, KEYEVENTF_KEYUP, TAG_OWN));
}

pub(super) fn apply_queued_fix() {
    let Some((fix, end_vk)) = with_state(|s| s.queued.take()).flatten() else {
        return;
    };
    let mut inputs = Vec::new();
    for _ in 0..fix.erase {
        tap(&mut inputs, VK_BACK.0);
    }
    for unit in fix.text.encode_utf16() {
        inputs.push(key_input(0, unit, KEYEVENTF_UNICODE, TAG_OWN));
        inputs.push(key_input(
            0,
            unit,
            KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
            TAG_OWN,
        ));
    }
    if let Some(vk) = end_vk {
        tap(&mut inputs, vk);
    }
    inputs.push(key_input(VK_MARKER, 0, KEYEVENTF_KEYUP, TAG_END));
    unsafe {
        let sent = SendInput(&inputs, size_of::<INPUT>() as i32);
        debug(format_args!(
            "fix: {} Backspaces, {} letters, end {end_vk:?}, sent {sent} of {}",
            fix.erase,
            fix.text.chars().count(),
            inputs.len()
        ));
        if sent as usize != inputs.len() {
            // Windows blocked the input, often for an elevated window. Stop waiting for the marker.
            MARKERS.set(MARKERS.get().saturating_sub(1));
            post(WM_APP_REPLAY);
        }
        with_state(|s| s.expect = Some((fix.switch_to, Instant::now())));
        switch_layout(GetForegroundWindow(), fix.switch_to);
    }
}
