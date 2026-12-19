//! Measurement, not a gate (M61-002 part 3): the sidebar tree, tabs and the workspace save in
//! a big vault. Folders of 100 notes, one line each.
//! `cargo test --release -p app-ui --lib tree_scale_cost -- --ignored --nocapture --test-threads=1`
//! `KSIC_BENCH_NOTES=5000,50000` narrows it; `KSIC_BENCH_RUNS=5` sets the repeat count.

use super::*;
use std::time::{Duration, Instant};

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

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

fn repeat<T>(runs: usize, mut f: impl FnMut() -> T) -> Duration {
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

#[gpui_kit::test]
#[ignore = "measurement"]
fn tree_scale_cost(cx: &mut TestAppContext) {
    let sizes: Vec<usize> = std::env::var("KSIC_BENCH_NOTES")
        .map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect())
        .unwrap_or_else(|_| vec![5_000, 50_000]);
    let runs: usize = std::env::var("KSIC_BENCH_RUNS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(5);
    for total in sizes {
        let temp = tempfile::tempdir().expect("temp vault");
        for n in 0..total {
            write(
                &temp
                    .path()
                    .join(format!("d{}/note-{}.md", n / 100, n % 100)),
                &format!("# Note {n}\n"),
            );
        }
        println!("\n== {total} notes");
        let rss0 = rss_anon_kib();
        let t = Instant::now();
        let (handle, shell) = open_shell(Some(temp.path().to_path_buf()), cx);
        cx.run_until_parked();
        println!("open_shell + settle             {:>10.2?}", t.elapsed());
        let first = cx
            .update_window(handle, |_, window, cx| {
                let t = Instant::now();
                window.render_frame(cx);
                t.elapsed()
            })
            .expect("first frame");
        println!("first frame                     {:>10.2?}", first);
        let steady = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                repeat(runs * 4, || window.render_frame(cx))
            })
            .expect("steady");
        println!("steady frame                    {:>10.2?}", steady);
        println!(
            "RssAnon after the first frames  {:>7} KiB (+{} KiB)",
            rss_anon_kib(),
            rss_anon_kib().saturating_sub(rss0)
        );

        // Scroll: put the list at three depths and draw.
        let rows = cx.update(|cx| shell.read(cx).tree.len());
        let scroll = cx
            .update_window(handle, |_, window, cx| {
                let handle =
                    cx.read_entity(&shell, |s, _| s.tree_scroll.0.borrow().base_handle.clone());
                let mut times = Vec::new();
                for step in 0..runs * 4 {
                    let y = px(-(((step * 7919) % rows.max(1)) as f32) * 28.);
                    handle.set_offset(point(px(0.), y));
                    let t = Instant::now();
                    window.render_frame(cx);
                    times.push(t.elapsed());
                }
                median(times)
            })
            .expect("scroll");
        println!(
            "frame at a new scroll offset    {:>10.2?} ({rows} rows)",
            scroll
        );

        // Fold and unfold one folder: the tree is rebuilt, the workspace is queued.
        let toggle = cx
            .update_window(handle, |_, window, cx| {
                let d = repeat(runs, || {
                    shell.update(cx, |shell, cx| shell.toggle_folder("d3", cx));
                    window.render_frame(cx);
                });
                // an even count leaves it as found
                d
            })
            .expect("toggle");
        cx.run_until_parked();
        println!("toggle a folder (+ frame)       {:>10.2?}", toggle);
        let rebuild =
            cx.update(|cx| shell.update(cx, |shell, _| repeat(runs, || shell.rebuild_tree())));
        println!("rebuild_tree alone              {:>10.2?}", rebuild);
        let reload =
            cx.update(|cx| shell.update(cx, |shell, cx| repeat(runs, || shell.reload_tree(cx))));
        println!("reload_tree (walk + rebuild)    {:>10.2?}", reload);
        let ranked = cx.update(|cx| {
            let notes = shell
                .read(cx)
                .vault
                .as_ref()
                .map(|v| v.notes.clone())
                .unwrap_or_default();
            [("note 4", "n4"), ("empty", ""), ("d3/1", "d3/1")]
                .map(|(label, q)| (label, repeat(runs, || format::rank_paths(&notes, q).len())))
        });
        for (label, d) in ranked {
            println!("rank_paths ({label:<6})             {d:>10.2?}");
        }

        // Tabs: open 30 notes, cycle through them, and cost the workspace save.
        let open = cx
            .update_window(handle, |_, window, cx| {
                let t = Instant::now();
                for n in 0..30 {
                    shell.update(cx, |shell, cx| {
                        shell.open_note(
                            format!("d{}/note-{}.md", n / 10, n % 10),
                            OpenMode::NewTab,
                            window,
                            cx,
                        );
                    });
                }
                t.elapsed()
            })
            .expect("open 30");
        cx.run_until_parked();
        println!(
            "open 30 tabs (calls) / settle   {:>10.2?} / {:?}",
            open,
            t.elapsed()
        );
        let count = cx.update(|cx| shell.read(cx).tabs.len());
        let switch = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                let mut i = 0;
                repeat(runs * 6, || {
                    i = (i + 1) % count;
                    shell.update(cx, |shell, cx| shell.activate_tab(i, window, cx));
                    window.render_frame(cx);
                })
            })
            .expect("switch");
        cx.run_until_parked();
        println!("switch tab (+ frame), {count} tabs     {:>10.2?}", switch);
        let steady_tabs = cx
            .update_window(handle, |_, window, cx| {
                repeat(runs * 4, || window.render_frame(cx))
            })
            .expect("steady with tabs");
        println!("steady frame, {count} tabs open     {:>10.2?}", steady_tabs);
        let save = cx.update(|cx| {
            shell.update(cx, |shell, cx| {
                repeat(runs * 4, || shell.save_workspace(cx))
            })
        });
        cx.run_until_parked();
        println!("save_workspace call (UI thread) {:>10.2?}", save);
        println!("RssAnon at the end              {:>7} KiB", rss_anon_kib());
        cx.update_window(handle, |_, window, _| window.remove_window())
            .ok();
        cx.run_until_parked();
    }
}
