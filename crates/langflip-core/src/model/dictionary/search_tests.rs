use super::Dictionary;
use std::fmt::Write as _;
use std::hint::black_box;
use std::time::{Duration, Instant};

fn previous(d: &Dictionary, query: &str) -> (Option<usize>, bool) {
    let exact = d
        .partition_point(0..d.len(), |w| w <= query)
        .checked_sub(1)
        .filter(|&i| d.word(i) == query);
    let i = d.partition_point(0..d.len(), |w| w < query);
    (exact, i < d.len() && d.word(i).starts_with(query))
}

fn indexed(d: &Dictionary, query: &str) -> (Option<usize>, bool) {
    (d.find(query), d.starts_word(query))
}

#[test]
fn dictionary_buckets_preserve_full_search_results() {
    let mut text = String::from("\t11\na\t10\na\t20\n\0a\n\u{7f}\né\n漢\n🙂\nԀ\n");
    let mut queries = vec!["", "a", "aa", "\0", "\0a", "z", "é", "漢", "🙂", "Ԁ"];
    let mut cyrillic = Vec::new();
    for c in '\u{400}'..='\u{47f}' {
        writeln!(text, "{c}word\t42").unwrap();
        cyrillic.push(c.to_string());
        cyrillic.push(format!("{c}word"));
        cyrillic.push(format!("{c}miss"));
    }
    queries.extend(cyrillic.iter().map(String::as_str));
    for d in [Dictionary::new(&text), Dictionary::new("")] {
        for query in &queries {
            assert_eq!(indexed(&d, query), previous(&d, query), "{query:?}");
        }
    }
}

fn measure(
    d: &Dictionary,
    queries: &[String],
    lookup: impl Fn(&Dictionary, &str) -> (Option<usize>, bool),
) -> Duration {
    let start = Instant::now();
    for _ in 0..100 {
        for query in queries {
            black_box(lookup(black_box(d), black_box(query)));
        }
    }
    start.elapsed()
}

#[test]
#[ignore = "comparative release-mode benchmark; run explicitly in checks"]
fn dictionary_bucket_lookup_benchmark() {
    let russian = "абвгдеёжзийклмнопрстуфхцчшщъыьэюя";
    for (label, alphabet) in [
        ("English", "abcdefghijklmnopqrstuvwxyz"),
        ("Russian", russian),
    ] {
        let mut text = String::new();
        let mut queries = Vec::new();
        for c in alphabet.chars() {
            for i in 0..1000 {
                writeln!(text, "{c}word{i:04}\t42").unwrap();
            }
            for i in (0..1000).step_by(50) {
                queries.push(format!("{c}word{i:04}"));
                queries.push(format!("{c}word{i:03}"));
                queries.push(format!("{c}miss{i:04}"));
            }
        }
        let d = Dictionary::new(&text);
        let mut before = [Duration::ZERO; 7];
        let mut after = [Duration::ZERO; 7];
        for i in 0..before.len() {
            if i % 2 == 0 {
                before[i] = measure(&d, &queries, previous);
                after[i] = measure(&d, &queries, indexed);
            } else {
                after[i] = measure(&d, &queries, indexed);
                before[i] = measure(&d, &queries, previous);
            }
        }
        before.sort_unstable();
        after.sort_unstable();
        println!(
            "Dictionary {label}: {} query pairs, median of 7 pairs: full range {:.3} ms, buckets {:.3} ms",
            100 * queries.len(),
            before[3].as_secs_f64() * 1_000.0,
            after[3].as_secs_f64() * 1_000.0,
        );
    }
}
