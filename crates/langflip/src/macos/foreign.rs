use super::*;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    pub(super) fn TISCopyCurrentKeyboardInputSource() -> *mut c_void;
    pub(super) fn TISCreateInputSourceList(
        properties: CFDictionaryRef,
        include_all: bool,
    ) -> CFArrayRef;
    pub(super) fn TISGetInputSourceProperty(source: *mut c_void, key: CFStringRef)
    -> *const c_void;
    pub(super) fn TISSelectInputSource(source: *mut c_void) -> i32;
    pub(super) fn IsSecureEventInputEnabled() -> bool;
    pub(super) static kTISPropertyInputSourceLanguages: CFStringRef;
    pub(super) static kTISPropertyInputSourceIsSelectCapable: CFStringRef;
}
