use super::*;

/// Returns true to swallow the event.
pub(super) fn on_key(s: &mut State, info: &KBDLLHOOKSTRUCT, down: bool) -> bool {
    if !down {
        return false;
    }
    let vk = VIRTUAL_KEY(info.vkCode as u16);
    if vk == VK_PAUSE {
        return manual_fix(s);
    }
    if is_modifier(vk) {
        return false;
    }
    // A character another app types with `KEYEVENTF_UNICODE`. Its scan code holds the character:
    // read as a scan code, the character "1" would be the N key.
    if vk == VK_PACKET {
        drop_word(s, "text from another app");
        return false;
    }
    if !s.settings.enabled || s.skip_window || s.password {
        s.engine.reset();
        s.engine.forget_fix();
        return false;
    }
    if pressed(VK_CONTROL) || pressed(VK_MENU) || pressed(VK_LWIN) || pressed(VK_RWIN) {
        // Ctrl+Z right after a fix: the person takes it back, and the word becomes an exception.
        if pressed(VK_CONTROL) && !pressed(VK_MENU) && key_for_scan(info.scanCode) == Some(Key::Z) {
            debug(format_args!(
                "ctrl+z, a fix just before {}",
                s.engine.reject()
            ));
        }
        lose_word(s, "shortcut");
        return false;
    }
    let extended = info.flags.0 & LLKHF_EXTENDED.0 != 0;
    let shift = pressed(VK_SHIFT);
    // The numpad "/" shares the scan code of "/" and comes extended.
    let sign = sign_for_scan(info.scanCode, shift).filter(|_| !extended);
    if s.skip_word {
        s.skip_word = !matches!(vk, VK_SPACE | VK_RETURN | VK_TAB) && sign.is_none();
        s.engine.reset();
        return false;
    }
    if vk == VK_BACK {
        s.engine.backspace(s.last_end_vk == VK_SPACE);
        return false;
    }
    if let Some(sign) = sign {
        s.last_end_vk = vk;
        let lang = layout(s);
        let keys = s.engine.word_len();
        let fix = s.engine.sign(sign, shift, lang);
        let erase = fix.as_ref().map(|f| f.erase);
        debug(format_args!(
            "sign end in {lang:?}: {keys} keys, fix of {erase:?} keys"
        ));
        if let Some(fix) = fix {
            queue(s, fix, None);
            return true;
        }
        return false;
    }
    // A digit with Shift types other signs in each layout, so it clears the word below.
    let key = key_for_scan(info.scanCode).filter(|k| !extended && !(k.is_digit() && shift));
    if let Some(key) = key {
        let caps = unsafe { GetKeyState(VK_CAPITAL.0.into()) } & 1 != 0;
        let lang = layout(s);
        if let Some(fix) = s.engine.key(Stroke::new(key, shift, caps), lang) {
            debug(format_args!(
                "switch while typed in {lang:?}: fix of {} keys",
                fix.erase
            ));
            queue(s, fix, None);
            return true;
        }
        return false;
    }
    if matches!(vk, VK_SPACE | VK_RETURN | VK_TAB) {
        s.last_end_vk = vk;
        let lang = layout(s);
        let keys = s.engine.word_len();
        let fix = s.engine.end_word(lang);
        // The log keeps the decision, not the word.
        let erase = fix.as_ref().map(|f| f.erase);
        debug(format_args!(
            "word end in {lang:?}: {keys} keys, fix of {erase:?} keys"
        ));
        if let Some(fix) = fix {
            queue(s, fix, Some(vk.0));
            return true;
        }
        return false;
    }
    lose_word(s, "other key");
    false
}
