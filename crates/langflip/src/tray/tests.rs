use super::*;

/// Windows keeps 127 characters of a tray tooltip.
const TOOLTIP_MAX: usize = 127;
const LANGS: [Option<Lang>; 3] = [Some(Lang::En), Some(Lang::Ru), None];

#[test]
fn each_layout_has_a_32_px_rgba_icon() {
    for lang in LANGS {
        let (rgba, size) = rgba(true, lang);
        assert_eq!((size, rgba.len()), (32, 32 * 32 * 4));
    }
}

#[test]
fn layouts_look_different() {
    let [en, ru, other] = LANGS.map(|lang| rgba(true, lang).0);
    assert!(en != ru && en != other && ru != other);
}

#[test]
fn each_tooltip_names_the_layout_and_fits_windows() {
    for (locale, _) in crate::language::LANGUAGES {
        for on in [true, false] {
            let tip = tooltip(on, Some(Lang::Ru), locale);
            assert!(tip.ends_with("RU"), "{tip}");
            assert!(tip.encode_utf16().count() <= TOOLTIP_MAX, "{tip}");
            assert!(!tooltip(on, None, locale).contains("RU"));
        }
    }
}

#[test]
fn off_is_grey() {
    for lang in LANGS {
        let (rgba, _) = rgba(false, lang);
        assert!(
            rgba.as_chunks::<4>()
                .0
                .iter()
                .all(|[r, g, b, _]| r == g && g == b)
        );
    }
}
