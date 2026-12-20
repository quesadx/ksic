---
id: M61-030
title: A big PDF's whole file stays in memory for as long as its tab exists
phase: M61
status: todo
depends_on: [M61-006]
branch: ""
---

## Goal

A PDF tab that is not on screen holds a few KB, not the size of the file.

## Context

[M61-006](M61-006-garden-drawings-pdf.md) part 3 (PERFORMANCE.md Run 28, `pdf_scale_cost`): `load_pdf_file` reads
the whole file (`app_core::fs::read`) and `hayro::Pdf::new` keeps those bytes for as long as the document is Ready.
A hidden tab already drops its page cache and jobs (M49-001), but not the file:

| Fixture | File | `RssAnon` with the first page up | after the tab is hidden |
|---|---:|---:|---:|
| 500 pages of text | 1.9 MB | 19.4 MB | 39.8 MB (heap the allocator keeps) |
| 30 scanned pages (150 dpi RGB) | 55.9 MB | 70.7 MB | 97.0 MB (56 MB of it the file) |

A student's textbook scan is 20 to 100 MB, so three of them open in tabs hold their whole size in anonymous memory
while the user reads a note. No mmap (it needs `unsafe` or a new dependency).

## Scope

In: when a PDF tab is hidden and its file is over 8 MB, drop the parsed `Pdf` (and its bytes) with the page cache and
read it again when the tab is shown, keeping the zoom and the scroll position (the layout is rebuilt from the page
sizes the reload gives). A large PDF's reload costs about 100 ms (56 MB: read, parse 35 ms, first page 44 ms), shown
as the viewer's existing loading state; a small one is not worth it and keeps its document.

Out: hayro, the page raster, the cache sizes, a streaming reader (`Pdf::new` needs the whole `Vec`).

## Acceptance criteria

- [ ] Hiding the 56 MB fixture's tab frees its bytes (`RssAnon` falls by about 56 MB; measured, since the allocator
      may keep a freed mid-sized block), and showing it again restores the page the reader was on and the zoom.
- [ ] A test covers hide, show and the kept zoom and scroll; a small PDF keeps its document across a hide.
- [ ] `./scripts/check.sh` passes.

## Verification

```
python3 scripts/bench-pdf.py /tmp/ksic-pdf
KSIC_BENCH_PDF=/tmp/ksic-pdf/images30.pdf cargo test --release -p app-ui --lib pdf_scale_cost -- --ignored --nocapture --test-threads=1
```

## Log

- 2026-12-19 agent: filed by M61-006.

## Result
