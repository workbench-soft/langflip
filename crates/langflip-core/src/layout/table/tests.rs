use super::{TABLE, row};
use crate::layout::Key;
use std::hint::black_box;
use std::time::{Duration, Instant};

fn linear_row(key: Key) -> &'static (Key, char, char, char) {
    TABLE.iter().find(|r| r.0 == key).unwrap()
}

#[test]
fn indexed_rows_match_linear_lookup() {
    for &(key, ..) in &TABLE {
        assert_eq!(row(key), linear_row(key));
    }
}

fn measure(lookup: impl Fn(Key) -> &'static (Key, char, char, char)) -> Duration {
    let start = Instant::now();
    for _ in 0..20_000 {
        for &(key, ..) in &TABLE {
            black_box(lookup(black_box(key)));
        }
    }
    start.elapsed()
}

#[test]
#[ignore = "comparative release-mode benchmark; run explicitly in checks"]
fn layout_lookup_benchmark() {
    let mut before = [Duration::ZERO; 7];
    let mut after = [Duration::ZERO; 7];
    for i in 0..before.len() {
        if i % 2 == 0 {
            before[i] = measure(linear_row);
            after[i] = measure(row);
        } else {
            after[i] = measure(row);
            before[i] = measure(linear_row);
        }
    }
    before.sort_unstable();
    after.sort_unstable();
    println!(
        "layout lookup: {} keys, median of 7 pairs: linear {:.3} ms, indexed {:.3} ms",
        20_000 * TABLE.len(),
        before[3].as_secs_f64() * 1_000.0,
        after[3].as_secs_f64() * 1_000.0,
    );
}
