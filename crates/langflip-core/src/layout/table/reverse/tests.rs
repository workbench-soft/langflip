use super::{TABLE, stroke_for};
use crate::layout::{Lang, Stroke, strokes_for};
use std::hint::black_box;
use std::time::{Duration, Instant};

fn linear(c: char, lang: Lang) -> Option<Stroke> {
    TABLE.iter().find_map(|&(key, en, en_shift, ru)| {
        let (lower, upper) = match lang {
            Lang::En => (en, en_shift),
            Lang::Ru => (ru, ru.to_uppercase().next().unwrap_or(ru)),
        };
        if c == lower {
            Some(Stroke::new(key, false, false))
        } else if c == upper {
            Some(Stroke::new(key, true, false))
        } else {
            None
        }
    })
}

#[test]
fn reverse_index_matches_previous_lookup() {
    for lang in [Lang::En, Lang::Ru] {
        // Covers all supported keys and nearby unsupported ASCII/Cyrillic code points.
        for c in (0..=0x052f).filter_map(char::from_u32).chain(['日', '😀']) {
            assert_eq!(stroke_for(c, lang), linear(c, lang), "{lang:?} {c:?}");
        }
    }
    assert!(strokes_for("hello日", Lang::En).is_none());
    assert!(strokes_for("привет!", Lang::Ru).is_none());
    let expected: Option<Vec<Stroke>> = "Ёж42".chars().map(|c| linear(c, Lang::Ru)).collect();
    assert_eq!(strokes_for("Ёж42", Lang::Ru), expected);
}

fn measure(lookup: impl Fn(char, Lang) -> Option<Stroke>, chars: &[char], lang: Lang) -> Duration {
    let start = Instant::now();
    for _ in 0..20_000 {
        for &c in chars {
            black_box(lookup(black_box(c), black_box(lang)));
        }
    }
    start.elapsed()
}

#[test]
#[ignore = "comparative release-mode benchmark; run explicitly in checks"]
fn reverse_layout_lookup_benchmark() {
    for (lang, sample) in [
        (Lang::En, "Hello,World123!Don't[type]~"),
        (Lang::Ru, "ПриветЁжРабота123Съешь"),
    ] {
        let chars: Vec<char> = sample.chars().collect();
        let mut before = [Duration::ZERO; 7];
        let mut after = [Duration::ZERO; 7];
        for i in 0..before.len() {
            if i % 2 == 0 {
                before[i] = measure(linear, &chars, lang);
                after[i] = measure(stroke_for, &chars, lang);
            } else {
                after[i] = measure(stroke_for, &chars, lang);
                before[i] = measure(linear, &chars, lang);
            }
        }
        before.sort_unstable();
        after.sort_unstable();
        println!(
            "reverse layout {lang:?}: {} characters, median of 7 pairs: linear {:.3} ms, indexed {:.3} ms",
            20_000 * chars.len(),
            before[3].as_secs_f64() * 1_000.0,
            after[3].as_secs_f64() * 1_000.0,
        );
    }
}
