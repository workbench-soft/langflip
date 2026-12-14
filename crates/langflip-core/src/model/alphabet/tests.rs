use super::CharIndex;
use std::collections::HashMap;
use std::hint::black_box;
use std::time::{Duration, Instant};

const EN: &str = "abcdefghijklmnopqrstuvwxyz'";
const RU: &str = "абвгдеёжзийклмнопрстуфхцчшщъыьэюя";

fn indices(alphabet: &str) -> (HashMap<char, usize>, CharIndex) {
    let chars: Vec<_> = alphabet.chars().collect();
    let before = chars
        .iter()
        .enumerate()
        .map(|(i, &c)| (c, i + 1))
        .collect();
    (before, CharIndex::new(&chars))
}

#[test]
fn character_codes_match_hash_lookup() {
    for alphabet in [EN, RU, "aёé😀a\0\u{460}"] {
        let (before, after) = indices(alphabet);
        for c in (0..=0x460)
            .filter_map(char::from_u32)
            .chain(alphabet.chars())
            .chain(['日', '🚀'])
        {
            assert_eq!(after.get(c), before.get(&c).copied(), "{c:?}");
        }
    }
}

fn measure(chars: &[char], lookup: impl Fn(char) -> Option<usize>) -> Duration {
    let start = Instant::now();
    for _ in 0..20_000 {
        for &c in chars {
            black_box(lookup(black_box(c)));
        }
    }
    start.elapsed()
}

#[test]
#[ignore = "comparative release-mode benchmark; run explicitly in checks"]
fn alphabet_lookup_benchmark() {
    for (name, alphabet) in [("English", EN), ("Russian", RU)] {
        let (hash, direct) = indices(alphabet);
        let chars: Vec<_> = alphabet.chars().chain(['0', '.', '日']).collect();
        let mut before = [Duration::ZERO; 7];
        let mut after = [Duration::ZERO; 7];
        for i in 0..before.len() {
            let old = || measure(&chars, |c| hash.get(&c).copied());
            let new = || measure(&chars, |c| direct.get(c));
            if i % 2 == 0 {
                before[i] = old();
                after[i] = new();
            } else {
                after[i] = new();
                before[i] = old();
            }
        }
        before.sort_unstable();
        after.sort_unstable();
        println!(
            "{name} character lookup: {} operations, median of 7 pairs: hash {:.3} ms, direct {:.3} ms",
            20_000 * chars.len(),
            before[3].as_secs_f64() * 1_000.0,
            after[3].as_secs_f64() * 1_000.0,
        );
    }
}
