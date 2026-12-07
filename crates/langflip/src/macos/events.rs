use super::*;

pub(super) fn on_event(
    _proxy: CGEventTapProxy,
    kind: CGEventType,
    event: &CGEvent,
) -> CallbackResult {
    let drop = match kind {
        CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
            if access_allowed() {
                with_state(|s| s.tap.as_ref().map(CGEventTap::enable));
            }
            READY.store(false, std::sync::atomic::Ordering::Relaxed);
            false
        }
        CGEventType::KeyDown | CGEventType::KeyUp => {
            let down = matches!(kind, CGEventType::KeyDown);
            with_state(|s| {
                let drop = on_key(s, event, down);
                save_lists(s);
                drop
            })
            .unwrap_or(false)
        }
        _ => {
            with_state(|s| s.engine.reset());
            false
        }
    };
    if drop {
        CallbackResult::Drop
    } else {
        CallbackResult::Keep
    }
}
