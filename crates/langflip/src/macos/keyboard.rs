use super::*;

/// Returns true to drop the event.
pub(super) fn on_key(s: &mut State, event: &CGEvent, down: bool) -> bool {
    let tag = event.get_integer_value_field(EventField::EVENT_SOURCE_USER_DATA);
    let code = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE) as u16;
    let flags = event.get_flags();
    match tag {
        TAG_OWN => return false,
        TAG_END => {
            s.pending = false;
            for (code, down, flags) in std::mem::take(&mut s.held) {
                post_key(code, down, flags, TAG_REPLAY);
            }
            return true;
        }
        _ => {}
    }
    // Replayed keys come here too: one that started a fix holds the ones replayed after it, which
    // would reach the app ahead of that fix.
    if s.pending {
        s.held.push((code, down, flags));
        return true;
    }
    if !down {
        return false;
    }
    front_app_check(s);

    let control = flags.contains(CGEventFlags::CGEventFlagControl);
    let shift = flags.contains(CGEventFlags::CGEventFlagShift);
    if code == KeyCode::F12 && control {
        let fix = if shift {
            s.engine.convert(current_lang())
        } else {
            s.engine.undo()
        };
        if let Some(fix) = fix {
            let fix = fix.for_end_key(s.last_end_key == KeyCode::SPACE);
            // Only a word Space finished had an end key, which the fix erased and types again.
            let end = fix.retype_end.then_some(s.last_end_key);
            send_fix(s, fix, end);
            return true;
        }
        return false;
    }
    let secure = unsafe { IsSecureEventInputEnabled() };
    let shortcut = control
        || flags.contains(CGEventFlags::CGEventFlagCommand)
        || flags.contains(CGEventFlags::CGEventFlagAlternate);
    // Cmd+Z right after a fix: the person takes it back, and the word becomes an exception.
    if code == KeyCode::ANSI_Z && flags.contains(CGEventFlags::CGEventFlagCommand) {
        s.engine.reject();
    }
    if !s.settings.enabled
        || !READY.load(std::sync::atomic::Ordering::Relaxed)
        || s.skip_app
        || secure
        || shortcut
    {
        s.engine.reset();
        return false;
    }
    if code == KeyCode::DELETE {
        s.engine.backspace(s.last_end_key == KeyCode::SPACE);
        return false;
    }
    if let Some(sign) = sign_for_code(code, shift) {
        s.last_end_key = code;
        if let Some(fix) = s.engine.sign(sign, shift, current_lang()) {
            send_fix(s, fix, None);
            return true;
        }
        return false;
    }
    if let Some(key) = key_for_code(code).filter(|k| !(k.is_digit() && shift)) {
        let caps = flags.contains(CGEventFlags::CGEventFlagAlphaShift);
        if let Some(fix) = s.engine.key(Stroke::new(key, shift, caps), current_lang()) {
            send_fix(s, fix, None);
            return true;
        }
        return false;
    }
    if matches!(code, KeyCode::SPACE | KeyCode::RETURN | KeyCode::TAB) {
        s.last_end_key = code;
        if let Some(fix) = s.engine.end_word(current_lang()) {
            send_fix(s, fix, Some(code));
            return true;
        }
        return false;
    }
    s.engine.reset();
    false
}
