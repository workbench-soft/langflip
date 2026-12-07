pub(super) use std::cell::RefCell;
pub(super) use std::ffi::c_void;

pub(super) use core_foundation::array::{CFArray, CFArrayRef};
pub(super) use core_foundation::base::{CFType, TCFType};
pub(super) use core_foundation::boolean::CFBoolean;
pub(super) use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
pub(super) use core_foundation::runloop::{
    CFRunLoop, CFRunLoopTimer, CFRunLoopTimerRef, kCFRunLoopCommonModes,
};
pub(super) use core_foundation::string::{CFString, CFStringRef};
pub(super) use core_graphics::event::{
    CGEvent, CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventTapProxy, CGEventType, CallbackResult, EventField, KeyCode,
};
pub(super) use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
pub(super) use langflip_core::{Engine, Fix, Key, Lang, Sign, Stroke};
pub(super) use objc2::MainThreadMarker;
pub(super) use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSWorkspace};

pub(super) use crate::language;
pub(super) use crate::settings::Settings;
pub(super) use crate::tray::{Action, Tray};
