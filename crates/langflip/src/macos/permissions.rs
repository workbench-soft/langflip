use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
pub(super) static READY: AtomicBool = AtomicBool::new(false);
thread_local! { static LAST: RefCell<Option<Instant>> = const { RefCell::new(None) }; }

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
    fn AXIsProcessTrusted() -> bool;
    fn CGPreflightListenEventAccess() -> bool;
    fn CGEventTapIsEnabled(tap: core_foundation::mach_port::CFMachPortRef) -> bool;
    fn CGRequestListenEventAccess() -> bool;
    static kAXTrustedCheckOptionPrompt: CFStringRef;
}

/// Shows the system prompts for Accessibility and Input Monitoring on the first run.
pub(super) fn ask_for_access() {
    unsafe {
        let key = CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt);
        let options = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::true_value())]);
        AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef());
        CGRequestListenEventAccess();
    }
}

pub(super) fn access_allowed() -> bool {
    unsafe { AXIsProcessTrusted() && CGPreflightListenEventAccess() }
}
pub fn permission_status() -> serde_json::Value {
    serde_json::json!({"accessibility": unsafe {AXIsProcessTrusted()},
        "monitoring": unsafe {CGPreflightListenEventAccess()}, "ready": READY.load(Ordering::Relaxed)})
}
pub(super) fn show_problem(s: &State) {
    if let Some(tray) = &s.tray {
        let issue =
            s.settings.issue.as_deref().or_else(|| {
                (!READY.load(Ordering::Relaxed)).then_some("Keyboard access is not ready")
            });
        tray.set_problem(issue);
        tray.set_enabled(s.settings.enabled);
    }
}
pub(super) fn refresh_access() {
    if LAST.with(|last| {
        last.borrow()
            .is_some_and(|at| at.elapsed() < Duration::from_secs(2))
    }) {
        return;
    }
    LAST.set(Some(Instant::now()));
    with_state(reload_settings);
    if !access_allowed() {
        READY.store(false, Ordering::Relaxed);
        with_state(|s| {
            s.engine.reset();
            show_problem(s);
        });
        return;
    }
    with_state(|s| {
        if s.tap.is_none() {
            s.tap = create_tap();
        }
        let ready = s.tap.as_ref().is_some_and(|tap| {
            tap.enable();
            unsafe { CGEventTapIsEnabled(tap.mach_port().as_concrete_TypeRef()) }
        });
        READY.store(ready, Ordering::Relaxed);
        show_problem(s);
    });
}
fn create_tap() -> Option<CGEventTap<'static>> {
    let events = vec![
        CGEventType::KeyDown,
        CGEventType::KeyUp,
        CGEventType::LeftMouseDown,
        CGEventType::RightMouseDown,
        CGEventType::OtherMouseDown,
    ];
    let tap = CGEventTap::new(
        CGEventTapLocation::Session,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::Default,
        events,
        on_event,
    )
    .ok()?;
    let source = tap.mach_port().create_runloop_source(0).ok()?;
    CFRunLoop::get_current().add_source(&source, unsafe { kCFRunLoopCommonModes });
    Some(tap)
}
