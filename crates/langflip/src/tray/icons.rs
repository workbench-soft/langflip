use super::*;

/// The app icon with the layout in the corner, as 32 px RGBA. `mise run tray-icons` renders the
/// PNGs in `assets/tray` from their SVGs, and build.rs decodes them.
const EN_RGBA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/en.rgba"));
const RU_RGBA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ru.rgba"));
const OTHER_RGBA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/other.rgba"));
const SIZE: u32 = 32;
/// The app icon with `EN` or `RU` in the corner, grey when off. Another layout shows the app icon alone.
pub(super) fn rgba(on: bool, lang: Option<Lang>) -> (Vec<u8>, u32) {
    let mut rgba = match lang {
        Some(Lang::En) => EN_RGBA,
        Some(Lang::Ru) => RU_RGBA,
        None => OTHER_RGBA,
    }
    .to_vec();
    if !on {
        for [r, g, b, _] in rgba.as_chunks_mut::<4>().0 {
            let grey = (u32::from(*r) * 30 + u32::from(*g) * 59 + u32::from(*b) * 11) / 100;
            [*r, *g, *b] = [grey as u8; 3];
        }
    }
    (rgba, SIZE)
}

pub(super) fn icon(on: bool, lang: Option<Lang>) -> Icon {
    let (rgba, size) = rgba(on, lang);
    Icon::from_rgba(rgba, size, size).expect("icon size matches its pixels")
}
