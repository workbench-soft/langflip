use super::char_for;
use crate::layout::table::{TABLE, row};
use crate::layout::{Lang, Stroke, is_letter, strokes_for};
use std::hint::black_box;
use std::time::{Duration, Instant};

fn previous(stroke: Stroke, lang: Lang) -> char {
    let &(_, en, en_shift, ru) = row(stroke.key);
    let upper = if is_letter(stroke.key, lang) {
        stroke.shift ^ stroke.caps
    } else {
        stroke.shift
    };
    match lang {
        Lang::En if upper => en_shift,
        Lang::En => en,
        Lang::Ru if upper => ru.to_uppercase().next().unwrap_or(ru),
        Lang::Ru => ru,
    }
}

#[test]
fn case_encoding_matches_unicode_for_every_key_and_modifier() {
    for &(key, _, _, _) in &TABLE {
        for lang in [Lang::En, Lang::Ru] {
            for shift in [false, true] {
                for caps in [false, true] {
                    let stroke = Stroke::new(key, shift, caps);
                    assert_eq!(char_for(stroke, lang), previous(stroke, lang));
                }
            }
        }
    }
}

fn measure(encode: impl Fn(Stroke, Lang) -> char, sample: &[Stroke]) -> Duration {
    let start = Instant::now();
    for _ in 0..20_000 {
        for &stroke in sample {
            black_box(encode(black_box(stroke), black_box(Lang::Ru)));
        }
    }
    start.elapsed()
}

#[test]
#[ignore = "comparative release-mode benchmark; run explicitly in checks"]
fn russian_case_lookup_benchmark() {
    for (label, text) in [
        ("mixed", "ПриветЁжРабота123Съешь"),
        ("uppercase", "ПРИВЕТЁЖРАБОТА123СЪЕШЬ"),
    ] {
        let strokes = strokes_for(text, Lang::Ru).unwrap();
        let mut before = [Duration::ZERO; 7];
        let mut after = [Duration::ZERO; 7];
        for i in 0..before.len() {
            if i % 2 == 0 {
                before[i] = measure(previous, &strokes);
                after[i] = measure(char_for, &strokes);
            } else {
                after[i] = measure(char_for, &strokes);
                before[i] = measure(previous, &strokes);
            }
        }
        before.sort_unstable();
        after.sort_unstable();
        println!(
            "Russian case {label}: {} characters, median of 7 pairs: Unicode {:.3} ms, fixed layout {:.3} ms",
            20_000 * strokes.len(),
            before[3].as_secs_f64() * 1_000.0,
            after[3].as_secs_f64() * 1_000.0,
        );
    }
}
