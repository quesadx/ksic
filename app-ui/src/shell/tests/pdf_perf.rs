//! Measurement, not a gate (M61-006 part 3): a big PDF opened and read in the viewer. One file
//! per process, so the `RssAnon` rows are first-load figures; the test scheduler runs the
//! background jobs (parse, page rasters) inline, so "until ready" is the sum of the work, not a
//! UI-thread freeze, and frames are the headless harness (element tree and layout, not the GPU).
//!
//! ```text
//! scripts/bench-pdf.py /tmp/ksic-pdf
//! KSIC_BENCH_PDF=/tmp/ksic-pdf/text500.pdf \
//!   cargo test --release -p app-ui --lib pdf_scale_cost -- --ignored --nocapture --test-threads=1
//! ```

use super::*;
use gpui_kit::{InputEvent as _, ScrollDelta, ScrollEvent};
use std::time::{Duration, Instant};

fn rss_anon_kib() -> usize {
    app_core::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("RssAnon:"))
                .and_then(|v| v.trim().trim_end_matches("kB").trim().parse().ok())
        })
        .unwrap_or(0)
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

/// Pump frames and background jobs until every visible page has an image, or a limit.
/// Returns how long that took and how many frames it needed.
fn until_visible_ready(
    handle: AnyWindowHandle,
    shell: &Entity<Shell>,
    cx: &mut TestAppContext,
) -> (Duration, usize) {
    let t = Instant::now();
    for frames in 1..=400 {
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| window.render_frame(cx))
            .expect("frame");
        let ready = cx.update(|cx| {
            let shell = shell.read(cx);
            shell.pdf.visible_range("bench.pdf").is_some_and(|range| {
                !range.is_empty()
                    && range
                        .into_iter()
                        .all(|page| shell.pdf.has_image("bench.pdf", page))
            })
        });
        if ready {
            return (t.elapsed(), frames);
        }
    }
    (t.elapsed(), 400)
}

#[gpui_kit::test]
#[ignore = "measurement"]
fn pdf_scale_cost(cx: &mut TestAppContext) {
    let source = std::env::var("KSIC_BENCH_PDF").expect("KSIC_BENCH_PDF=<a PDF>");
    let temp = fixture_vault();
    fs::copy(&source, temp.path().join("bench.pdf")).expect("copy the PDF");
    let file_bytes = fs::metadata(temp.path().join("bench.pdf"))
        .expect("size")
        .len();
    let (handle, shell) = open_shell(Some(temp.path().to_path_buf()), cx);
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .expect("first frame");
    let rss_start = rss_anon_kib();

    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        assert!(shell.update(cx, |shell, cx| shell.open_file("bench.pdf", window, cx)));
    })
    .expect("open");
    let (_, frames) = until_visible_ready(handle, &shell, cx);
    let pages = cx.update(|cx| shell.read(cx).pdf.page_count("bench.pdf").unwrap_or(0));
    println!("{pages} pages, {file_bytes} bytes");
    println!(
        "open to the first page on screen: {:?} ({frames} frames)",
        t.elapsed()
    );
    println!(
        "RssAnon: {rss_start} KiB before, {} KiB with the first page up (cache {} bytes)",
        rss_anon_kib(),
        cx.update(|cx| shell.read(cx).pdf.cache_bytes("bench.pdf"))
    );

    cx.update_window(handle, |_, window, cx| {
        for _ in 0..3 {
            window.render_frame(cx);
        }
        let frames = 60u32;
        let t = Instant::now();
        for _ in 0..frames {
            window.render_frame(cx);
        }
        println!("idle frame: {:?}", t.elapsed() / frames);
        let center = window.find("pdf-scroll").bounds().center();
        let scroll = |window: &mut Window, cx: &mut App, dy: f32| {
            window.dispatch_event(
                ScrollEvent {
                    position: center,
                    delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                    modifiers: Modifiers::default(),
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
            window.draw(cx).clear(cx);
        };
        let mut times = Vec::new();
        for _ in 0..frames {
            let t = Instant::now();
            scroll(window, cx, -1.);
            times.push(t.elapsed());
        }
        println!("scroll 1 px + frame: median {:?}", median(times));
    })
    .expect("frames");

    // Page down through the first screens: what the reader waits for after each press.
    let mut waits = Vec::new();
    for _ in 0..12 {
        cx.update_window(handle, |_, window, cx| {
            shell.update(cx, |shell, cx| shell.pdf_key("pagedown", window, cx));
        })
        .expect("page down");
        waits.push(until_visible_ready(handle, &shell, cx).0);
    }
    println!(
        "page down, until its pages are up: median {:?}, worst {:?}",
        median(waits.clone()),
        waits.iter().max().expect("waits")
    );

    // The far end, in one jump.
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.pdf_key("end", window, cx));
    })
    .expect("end");
    let (jump, frames) = until_visible_ready(handle, &shell, cx);
    println!("jump to the end, until its pages are up: {jump:?} ({frames} frames)");
    println!(
        "RssAnon after the jump: {} KiB (cache {} bytes)",
        rss_anon_kib(),
        cx.update(|cx| shell.read(cx).pdf.cache_bytes("bench.pdf"))
    );

    // A long read: every page of the document in turn, then the cache and the memory.
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.pdf_key("home", window, cx));
    })
    .expect("home");
    until_visible_ready(handle, &shell, cx);
    let steps = (pages * 3).min(400);
    let t = Instant::now();
    let mut peak = 0;
    for _ in 0..steps {
        cx.update_window(handle, |_, window, cx| {
            shell.update(cx, |shell, cx| shell.pdf_key("pagedown", window, cx));
        })
        .expect("page down");
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| window.render_frame(cx))
            .expect("frame");
        peak = peak.max(cx.update(|cx| shell.read(cx).pdf.cache_bytes("bench.pdf")));
    }
    println!(
        "read through {steps} page-downs without waiting: {:?}, cache peak {peak} bytes",
        t.elapsed()
    );
    until_visible_ready(handle, &shell, cx);
    println!(
        "RssAnon after the read: {} KiB (cache {} bytes)",
        rss_anon_kib(),
        cx.update(|cx| shell.read(cx).pdf.cache_bytes("bench.pdf"))
    );

    // Zoom in to the limit and let the visible pages render sharp.
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.pdf_key("home", window, cx));
    })
    .expect("home");
    until_visible_ready(handle, &shell, cx);
    for step in 1..=7 {
        cx.update_window(handle, |_, window, cx| {
            shell.update(cx, |shell, cx| shell.pdf_key("=", window, cx));
        })
        .expect("zoom in");
        let (wait, frames) = until_visible_ready(handle, &shell, cx);
        println!(
            "zoom step {step} (to {}%), until its pages are up: {wait:?} ({frames} frames), RssAnon {} KiB, cache {} bytes",
            cx.update(|cx| (shell.read(cx).pdf.zoom("bench.pdf").unwrap_or(0.) * 100.).round()),
            rss_anon_kib(),
            cx.update(|cx| shell.read(cx).pdf.cache_bytes("bench.pdf"))
        );
    }
    // Hide the tab: the cache goes with it.
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.activate_tab(0, window, cx));
        window.render_frame(cx);
    })
    .expect("hide");
    println!(
        "tab hidden: cache {} bytes, RssAnon {} KiB",
        cx.update(|cx| shell.read(cx).pdf.cache_bytes("bench.pdf")),
        rss_anon_kib()
    );
}
