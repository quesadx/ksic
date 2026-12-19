---
id: M61-022
title: The first index of 50,000 notes takes over a minute
phase: M61
status: todo
depends_on: []
branch: ""
---

## Goal

A vault with no index (first open, a deleted `.ksic/index.db`, a schema reread) shows "Indexing…" until
`Index::rescan` commits: 3-5 s at 5,000 notes and about 66 s at 50,000 (229 MB of notes, a 1.2 GB database).
Search and the Garden wait for it. Get the first index to a time proportional to the text, and let search
answer from what is indexed so far.

## Context

PERFORMANCE.md Run 26 part 2. M61-002 removed the largest piece (an `INSERT OR REPLACE` into `frontmatter`
that cost 740 us a note with foreign keys on: 3.7 s of 6 s at 5,000 notes). What is left, at 5,000 notes:
the two FTS5 inserts about 2 s (trigram 1.6 s of it), parse and the other tables 0.5 s, and the commit
(WAL checkpoint, 1.5-1.9 s, very variable with disk state). At 50,000 the run is 2x worse than linear:
one transaction, a 1.2 GB WAL, FTS5 merges. Measured and rejected there: commits every 500 notes
(inserts 2.0 s -> 6.2 s, each commit flushes an FTS segment that later merges), `cache_size` 64 MB,
`synchronous = OFF`, `journal_mode = OFF` (inserts 2.0 / 1.8 / 2.0 / 1.9 s: no change; the commit alone
varied 0.1-4.7 s between identical runs, so the disk state dominates it), `columnsize = 0` on both tables
(no change). Not rejected, not yet usable: `detail = column` on the trigram table cut that run's inserts from
2.0 s to 1.3 s, but FTS5 documents that phrase queries need `detail = full`, and a substring of four or more
characters is a phrase of trigrams; check whether the trigram tokenizer still answers it, or replace the
phrase with an `AND` of its trigrams plus a `LIKE` check on the few survivors.

## Scope

In:

- Measure batch sizes between 2,500 and 10,000 notes (one FTS segment merge budget per batch), and a
  first pass that indexes the word table first and the trigram table after, so word search is ready sooner.
- Resumable: a first index killed half way continues at the next start (rows are skipped by mtime and size
  already; check the links resolve for notes committed before their targets).
- Search while the first index runs, over what is committed ("Indexing, N of M notes" in the palette).

Out: dropping the trigram table or the substring search, any schema change without a migration.

## Acceptance criteria

- [ ] `index_stages` at 50,000: first index under 40 s and no worse than 1.2x linear from 5,000.
- [ ] Search works, with a notice, while the index is being built; a test kills the build and resumes it.
- [ ] `./scripts/check.sh` passes.

## Verification

```
KSIC_BENCH_NOTES=5000,50000 cargo test --release -p app-core --test index_bench -- --ignored --nocapture
nix develop -c ./scripts/check.sh
```

## Log

## Result
