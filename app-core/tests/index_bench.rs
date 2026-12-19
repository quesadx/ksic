// Measurement, not a gate (M61-002 part 2): every stage of opening and searching a big vault.
//
//   cargo test --release -p app-core --test index_bench -- --ignored --nocapture
//   KSIC_BENCH_NOTES=5000,50000 KSIC_BENCH_RUNS=5 ... (defaults: 5000,50000 and 5 runs)
//
// The vault is generated, deterministic and about 4 KB a note in folders of 100 notes. The
// walk, rescan and queries are warm-cache medians; `rebuild` and the first index are timed
// once per run on a fresh database file.
#![allow(clippy::disallowed_methods, clippy::unwrap_used, clippy::print_stdout)]

use std::path::Path;
use std::time::{Duration, Instant};

use app_core::fs;
use app_core::index::Index;
use app_core::vault::Vault;

/// A small deterministic generator (xorshift): the fixture must not change between runs.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const SYLLABLES: [&str; 24] = [
    "ka", "to", "ri", "mu", "sen", "dor", "lin", "vex", "qua", "bel", "nor", "pi", "zan", "tre",
    "mo", "fal", "gri", "hel", "jun", "wy", "cor", "dan", "eph", "ost",
];

/// Word `i` of a 4,000-word vocabulary; low `i` is common (squared pick below).
fn word(i: u64) -> String {
    let a = SYLLABLES[(i % 24) as usize];
    let b = SYLLABLES[((i / 24) % 24) as usize];
    let c = SYLLABLES[((i / 576) % 24) as usize];
    format!("{a}{b}{c}")
}

fn note(rng: &mut Rng, n: usize, total: usize) -> String {
    let mut text = String::with_capacity(4_300);
    text.push_str(&format!(
        "---\ntitle: Note {n}\ntags: [t{}, t{}]\ncreated: 2026-01-{:02}\n---\n\n",
        n % 40,
        n % 7,
        n % 28 + 1
    ));
    text.push_str(&format!("# Note {n} {}\n\n", word(rng.below(4000))));
    for section in 0..4 {
        text.push_str(&format!("## Part {section}\n\n"));
        for _ in 0..3 {
            for _ in 0..40 {
                // Squaring the pick makes a few words common and most rare, like prose.
                let r = rng.below(4000);
                text.push_str(&word(r * r / 4000));
                text.push(' ');
            }
            text.push_str("\n\n");
        }
        text.push_str(&format!(
            "See [[Note {}]] and [other](../d{}/note-{}.md) #t{}\n\n- [ ] item {}\n- [x] done {}\n\n",
            rng.below(total as u64),
            rng.below((total / 100).max(1) as u64),
            rng.below(100),
            rng.below(40),
            section,
            section
        ));
    }
    // One planted word per hundred notes, to time a rare word and a rare substring.
    if n % 100 == 7 {
        text.push_str("\nzyxquux plantedneedleword\n");
    }
    text
}

fn generate(root: &Path, total: usize) {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for n in 0..total {
        let dir = root.join(format!("d{}", n / 100));
        if n % 100 == 0 {
            fs::create_dir_all(&dir).unwrap();
        }
        fs::write(
            dir.join(format!("note-{}.md", n % 100)),
            note(&mut rng, n, total),
        )
        .unwrap();
    }
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

fn time<T>(runs: usize, mut f: impl FnMut() -> T) -> Duration {
    median(
        (0..runs)
            .map(|_| {
                let t = Instant::now();
                std::hint::black_box(f());
                t.elapsed()
            })
            .collect(),
    )
}

fn env_list(name: &str, default: &[usize]) -> Vec<usize> {
    std::env::var(name)
        .map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect())
        .unwrap_or_else(|_| default.to_vec())
}

#[test]
#[ignore = "measurement"]
fn index_stages() {
    let runs = env_list("KSIC_BENCH_RUNS", &[5])[0];
    for total in env_list("KSIC_BENCH_NOTES", &[5_000, 50_000]) {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("vault");
        let t = Instant::now();
        generate(&root, total);
        let bytes: u64 = (0..total.min(200))
            .map(|n| {
                fs::metadata(root.join(format!("d{}/note-{}.md", n / 100, n % 100)))
                    .unwrap()
                    .len()
            })
            .sum::<u64>()
            / total.min(200) as u64
            * total as u64;
        println!(
            "\n== {total} notes, about {} MB (generated in {:?})",
            bytes / 1_000_000,
            t.elapsed()
        );
        let vault = Vault::open(&root).unwrap();
        let db = temp.path().join("index.db");

        println!(
            "walk (list_entries)             {:>10.2?}",
            time(runs, || vault.list_entries().unwrap())
        );
        let paths = vault.list_notes().unwrap();
        println!(
            "Resolver::new (a wikilink click)  {:>10.2?}",
            time(runs, || app_core::index::Resolver::new(&paths))
        );
        println!(
            "read + hash every note          {:>10.2?}",
            time(runs.min(3), || {
                for p in &paths {
                    std::hint::black_box(vault.read_note_with_metadata(p).unwrap());
                }
            })
        );

        // First index: a fresh database file each run.
        let mut firsts = Vec::new();
        for _ in 0..runs.min(3) {
            let _ = fs::remove_file(&db);
            let _ = fs::remove_file(db.with_extension("db-wal"));
            let _ = fs::remove_file(db.with_extension("db-shm"));
            let mut index = Index::open(&db).unwrap();
            let t = Instant::now();
            index.rebuild(&vault).unwrap();
            firsts.push(t.elapsed());
        }
        println!("rebuild (first index)           {:>10.2?}", median(firsts));
        println!(
            "db size                         {:>7} MB",
            (fs::metadata(&db).unwrap().len()
                + fs::metadata(db.with_extension("db-wal")).map_or(0, |m| m.len()))
                / 1_000_000
        );
        // The same vault through `rescan` on an empty database (what a deleted index costs
        // the app on its next start).
        let _ = fs::remove_file(&db);
        let _ = fs::remove_file(db.with_extension("db-wal"));
        let _ = fs::remove_file(db.with_extension("db-shm"));
        let mut index = Index::open(&db).unwrap();
        let t = Instant::now();
        let stats = index.rescan(&vault).unwrap();
        println!(
            "rescan on an empty db           {:>10.2?} ({stats:?})",
            t.elapsed()
        );

        println!(
            "open existing index             {:>10.2?}",
            time(runs, || Index::open(&db).unwrap())
        );
        println!(
            "rescan, nothing changed         {:>10.2?}",
            time(runs, || index.rescan(&vault).unwrap())
        );
        let one = vec!["d3/note-4.md".to_owned()];
        println!(
            "sync_paths, one note (watcher)  {:>10.2?}",
            time(runs, || index.sync_paths(&vault, &one).unwrap())
        );
        println!(
            "note_paths                      {:>10.2?}",
            time(runs, || index.note_paths().unwrap())
        );
        println!(
            "note_summaries                  {:>10.2?}",
            time(runs, || index.note_summaries().unwrap())
        );
        println!(
            "link_edges                      {:>10.2?}",
            time(runs, || index.link_edges().unwrap())
        );

        for (label, query) in [
            ("search, common word", "katori"),
            ("search, rare word", "zyxquux"),
            ("search, two words", "katori molin"),
            ("search, substring (word hits)", "plantedneedle"),
            ("search, substring (no word hit)", "edleword zyx"),
            ("search, no match", "qqqqqqq"),
            ("search, 1 char", "k"),
        ] {
            // The app opens the index per query (`run_search`), so time that too.
            let warm = time(runs, || index.search(query, 50).unwrap());
            let cold = time(runs, || {
                Index::open(&db).unwrap().search(query, 50).unwrap()
            });
            let hits = index.search(query, 50).unwrap().len();
            println!("{label:<32}{warm:>10.2?}  (with Index::open {cold:.2?}, {hits} hits)");
        }
        println!(
            "backlinks of one note           {:>10.2?}",
            time(runs, || index.backlinks("d3/note-4.md").unwrap())
        );
    }
}
