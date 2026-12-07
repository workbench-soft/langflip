use super::*;

pub(super) fn lang_code(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en",
        Lang::Ru => "ru",
    }
}

/// The first language a keyboard input source declares.
pub(super) unsafe fn source_lang(source: *mut c_void) -> Option<String> {
    unsafe {
        let langs = TISGetInputSourceProperty(source, kTISPropertyInputSourceLanguages);
        if langs.is_null() {
            return None;
        }
        let langs: CFArray<CFType> = CFArray::wrap_under_get_rule(langs as CFArrayRef);
        let first = langs.get(0)?;
        first.downcast::<CFString>().map(|s| s.to_string())
    }
}

pub(super) fn current_lang() -> Option<Lang> {
    unsafe {
        let source = TISCopyCurrentKeyboardInputSource();
        if source.is_null() {
            return None;
        }
        let lang = source_lang(source);
        core_foundation::base::CFRelease(source);
        match lang.as_deref() {
            Some("en") => Some(Lang::En),
            Some("ru") => Some(Lang::Ru),
            _ => None,
        }
    }
}

/// Selects the first enabled keyboard source of this language.
pub(super) fn switch_layout(lang: Lang) {
    unsafe {
        let key = CFString::wrap_under_get_rule(kTISPropertyInputSourceIsSelectCapable);
        let filter = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::true_value())]);
        let list = TISCreateInputSourceList(filter.as_concrete_TypeRef(), false);
        if list.is_null() {
            return;
        }
        let list: CFArray<CFType> = CFArray::wrap_under_create_rule(list);
        for item in list.iter() {
            let source = item.as_CFTypeRef() as *mut c_void;
            if source_lang(source).as_deref() == Some(lang_code(lang)) {
                TISSelectInputSource(source);
                return;
            }
        }
    }
}
