use super::*;

pub(super) fn manual_fix(s: &mut State) -> bool {
    debug(format_args!("pause, pending {}", PENDING.get()));
    let fix = if pressed(VK_SHIFT) {
        let lang = layout(s);
        s.engine.convert(lang)
    } else {
        s.engine.undo()
    };
    if let Some(fix) = fix {
        let fix = fix.for_end_key(s.last_end_vk == VK_SPACE);
        // Only a word Space finished had an end key, which the fix erased and types again.
        let end = fix.retype_end.then_some(s.last_end_vk.0);
        queue(s, fix, end);
        return true;
    }
    false
}
