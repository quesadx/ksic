use super::*;
use std::time::Instant;

/// Measurement, not a gate: `cargo nextest run --release -p app-ui garden_frame --run-ignored all --no-capture`.
#[gpui_kit::test]
#[ignore = "measurement"]
fn garden_frame_cost(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().expect("vault");
    let n = 5000;
    for i in 0..n {
        write(
            &temp.path().join(format!("f{}/n{i}.md", i % 100)),
            &format!(
                "# n{i}\n\n[[n{}]] [[n{}]]\n{}",
                (i * 7 + 1) % n,
                (i * 13 + 5) % n,
                "x".repeat(i % 3000)
            ),
        );
    }
    let (handle, shell) = open_shell(Some(temp.path().to_path_buf()), cx);
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.show_garden(window, cx));
    })
    .expect("open");
    for _ in 0..20 {
        cx.run_until_parked();
    }
    cx.update_window(handle, |_, window, cx| {
        for _ in 0..3 {
            window.render_frame(cx);
        }
        let frames = 60;
        let t = Instant::now();
        for _ in 0..frames {
            window.render_frame(cx);
        }
        println!("garden idle frame: {:?}", t.elapsed() / frames);
        let t = Instant::now();
        for k in 0..frames {
            let sign = if k % 2 == 0 { 1. } else { -1. };
            shell.update(cx, |shell, cx| {
                shell.garden_pan_by((sign * 40., sign * 15.), window, cx)
            });
            window.render_frame(cx);
        }
        println!("garden pan frame:  {:?}", t.elapsed() / frames);
        // The same still frame with a wind blowing: every stem, tree and tuft sways.
        let _gale = garden::TestWind::blow(0.6);
        for _ in 0..3 {
            window.render_frame(cx);
        }
        let t = Instant::now();
        for _ in 0..frames {
            window.render_frame(cx);
        }
        println!("garden windy frame: {:?}", t.elapsed() / frames);
        drop(_gale);
        shell.update(cx, |shell, cx| shell.show_home(window, cx));
        for _ in 0..3 {
            window.render_frame(cx);
        }
        let t = Instant::now();
        for _ in 0..frames {
            window.render_frame(cx);
        }
        println!("home frame (shell baseline): {:?}", t.elapsed() / frames);
    })
    .expect("measure");
}

/// How long the Garden takes to appear, in the four ways a user meets it: the first open
/// (cold index), a return to its tab, the same after a note is saved elsewhere, and a
/// torn-off window. Each line is wall time with the background work run to completion
/// (the test scheduler runs it inline), so it is the sum a user waits, not a frame.
/// `cargo test -p app-ui --lib garden_open_cost -- --ignored --nocapture`.
#[gpui_kit::test]
#[ignore = "measurement"]
fn garden_open_cost(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().expect("vault");
    let state = tempfile::tempdir().expect("state");
    let n = 5000;
    for i in 0..n {
        write(
            &temp.path().join(format!("f{}/n{i}.md", i % 100)),
            &format!(
                "# n{i}\n\n[[n{}]] [[n{}]]\n{}",
                (i * 7 + 1) % n,
                (i * 13 + 5) % n,
                "x".repeat(i % 3000)
            ),
        );
    }
    let index = state.path().join("index.db");
    let (handle, shell) = open_shell_with_index(Some(temp.path().to_path_buf()), index, cx);
    cx.run_until_parked();
    let open = |cx: &mut TestAppContext, what: &str| {
        let t = Instant::now();
        cx.update_window(handle, |_, window, cx| {
            shell.update(cx, |shell, cx| shell.show_garden(window, cx));
        })
        .expect("open");
        cx.run_until_parked();
        let loaded = t.elapsed();
        cx.update_window(handle, |_, window, cx| window.render_frame(cx))
            .expect("frame");
        println!(
            "{what}: loaded {loaded:?}, first frame after {:?}",
            t.elapsed() - loaded
        );
    };
    open(cx, "first open (cold index)");
    for _ in 0..2 {
        cx.update_window(handle, |_, window, cx| {
            shell.update(cx, |shell, cx| shell.show_home(window, cx));
        })
        .expect("home");
        cx.run_until_parked();
        open(cx, "return to the tab");
    }
    // A save elsewhere reloads a visible Garden; the same load path.
    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.load_garden(window, cx));
    })
    .expect("reload");
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .expect("frame");
    println!("reload in place: {:?}", t.elapsed());

    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        let index = shell.read(cx).garden_index().expect("garden tab");
        shell.update(cx, |shell, cx| {
            shell.tear_off_tab_by_index(index, false, window, cx)
        });
    })
    .expect("tear off");
    cx.run_until_parked();
    let old = shell.entity_id();
    let (new_handle, new_shell) = cx.update(|cx| {
        Shell::live_windows(cx)
            .into_iter()
            .find(|(_, shell)| shell.entity_id() != old)
            .expect("torn-off shell")
    });
    let built = t.elapsed();
    cx.update_window(new_handle, |_, window, cx| window.render_frame(cx))
        .expect("new frame");
    let loaded = cx.update(|cx| {
        new_shell
            .read(cx)
            .garden_view()
            .is_some_and(|view| matches!(view.state, garden::GardenLoad::Loaded(_)))
    });
    println!(
        "tear-off: window built {built:?}, first frame after {:?}, garden loaded by then: {loaded}",
        t.elapsed() - built
    );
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

fn median(mut v: Vec<std::time::Duration>) -> std::time::Duration {
    v.sort();
    v[v.len() / 2]
}

/// The Garden at the sizes M61-006 holds it to: open, frames (idle, pan, zoom step, wind,
/// shell alone), Arrange (pick up, carry steps with their frames, drop) and memory.
/// `KSIC_BENCH_NOTES` (default 5000) notes spread over `KSIC_BENCH_FOLDERS` (default 100)
/// folders, two links each, one fresh process per size so the `RssAnon` rows are first-load
/// figures. The test scheduler runs background work inline, so "open" is the sum of the
/// background load and the first draw, not a UI-thread freeze.
/// `cargo test --release -p app-ui --lib garden_scale_cost -- --ignored --nocapture --test-threads=1`
#[gpui_kit::test]
#[ignore = "measurement"]
fn garden_scale_cost(cx: &mut TestAppContext) {
    let env = |name: &str, default: usize| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let (n, folders) = (
        env("KSIC_BENCH_NOTES", 5000),
        env("KSIC_BENCH_FOLDERS", 100),
    );
    let temp = tempfile::tempdir().expect("vault");
    let state = tempfile::tempdir().expect("state");
    for i in 0..n {
        write(
            &temp.path().join(format!("f{}/n{i}.md", i % folders)),
            &format!(
                "# n{i}\n\n[[n{}]] [[n{}]]\n{}",
                (i * 7 + 1) % n,
                (i * 13 + 5) % n,
                "x".repeat(i % 3000)
            ),
        );
    }
    let index = state.path().join("index.db");
    let (handle, shell) = open_shell_with_index(Some(temp.path().to_path_buf()), index, cx);
    cx.run_until_parked();
    // Noon, so every run paints the same light (shadows, bloom and clouds) whatever the clock.
    cx.update(|cx| {
        shell.update(cx, |shell, _| {
            shell.garden_time = app_runtime::GardenTime::At(12 * 60);
        });
    });
    let rss_shell = rss_anon_kib();
    // Build the index first, so the rows below are the Garden's and not the index's.
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.show_garden(window, cx));
    })
    .expect("warm");
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .expect("frame");
    println!(
        "RssAnon: {rss_shell} KiB with the vault open, {} KiB after the first Garden open (index built, world kept)",
        rss_anon_kib()
    );
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.show_home(window, cx));
        window.render_frame(cx);
    })
    .expect("home");
    cx.run_until_parked();
    let rss_before = rss_anon_kib();
    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.load_garden(window, cx));
    })
    .expect("load");
    cx.run_until_parked();
    println!("{n} notes, {folders} folders");
    println!("load (index warm), world laid out: {:?}", t.elapsed());
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.show_garden(window, cx));
        let t = Instant::now();
        window.render_frame(cx);
        println!("first frame: {:?}", t.elapsed());
        for _ in 0..3 {
            window.render_frame(cx);
        }
    })
    .expect("open");
    cx.run_until_parked();
    println!(
        "RssAnon: {rss_before} KiB before a reload, {} KiB after it (two worlds at the peak)",
        rss_anon_kib()
    );
    let runs = 30;
    let frame = |window: &mut Window, cx: &mut App, f: &mut dyn FnMut(&mut Window, &mut App)| {
        let mut times = Vec::new();
        for k in 0..runs {
            let t = Instant::now();
            f(window, cx);
            window.render_frame(cx);
            times.push(t.elapsed());
            let _ = k;
        }
        median(times)
    };
    cx.update_window(handle, |_, window, cx| {
        for _ in 0..3 {
            window.render_frame(cx);
        }
        let idle = frame(window, cx, &mut |_, _| {});
        println!("idle frame: {idle:?}");
        let mut k = 0;
        let pan = frame(window, cx, &mut |window, cx| {
            k += 1;
            let sign = if k % 2 == 0 { 1. } else { -1. };
            shell.update(cx, |shell, cx| {
                shell.garden_pan_by((sign * 40., sign * 15.), window, cx)
            });
        });
        println!("pan step + frame: {pan:?}");
        let mut k = 0;
        let zoom = frame(window, cx, &mut |window, cx| {
            k += 1;
            let factor = if k % 2 == 0 { 1. / 1.25 } else { 1.25 };
            shell.update(cx, |shell, cx| shell.garden_zoom(factor, None, window, cx));
        });
        println!("zoom step + frame: {zoom:?}");
        let _gale = garden::TestWind::blow(0.6);
        let windy = frame(window, cx, &mut |_, _| {});
        drop(_gale);
        println!("windy frame: {windy:?}");
        // Zoomed all the way out, every plant of the world is in the pane.
        for _ in 0..12 {
            shell.update(cx, |shell, cx| shell.garden_zoom(0.5, None, window, cx));
            window.render_frame(cx);
        }
        let out = frame(window, cx, &mut |_, _| {});
        println!("zoomed-out frame (the whole world in view): {out:?}");
        // The same with a wind: the most clouds a pane can hold, over every plant.
        let _gale = garden::TestWind::blow(0.6);
        let out_windy = frame(window, cx, &mut |_, _| {});
        drop(_gale);
        println!("zoomed-out windy frame: {out_windy:?}");
        for _ in 0..12 {
            shell.update(cx, |shell, cx| shell.garden_zoom(2., None, window, cx));
            window.render_frame(cx);
        }
        shell.update(cx, |shell, cx| shell.show_home(window, cx));
        window.render_frame(cx);
        let home = frame(window, cx, &mut |_, _| {});
        println!("home frame (shell alone): {home:?}");
        shell.update(cx, |shell, cx| shell.show_garden(window, cx));
        window.render_frame(cx);
    })
    .expect("frames");
    cx.run_until_parked();

    // Arrange: press `m`, pick a bed up, carry it up the pane a cell at a time, drop it.
    let rem = cx
        .update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.press("m", cx);
            f32::from(window.rem_size())
        })
        .expect("arrange");
    let (dx, dy) = (rem * scale::ISO_DX, rem * scale::ISO_DY);
    // The topmost bed, so carrying it up the pane crosses nothing.
    let (top, start) = cx
        .update_window(handle, |_, _, cx| {
            let view = shell.read(cx).garden_view().expect("garden");
            let top = (0..view.cells().len())
                .min_by_key(|&bed| {
                    let (u, v) = view.cells()[bed];
                    u + v
                })
                .expect("a bed");
            (top, view.bed_point(top, rem).expect("bed point"))
        })
        .expect("view");
    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| {
            assert!(
                shell.garden_grab(start, rem, cx),
                "the top bed is picked up"
            );
        });
        window.render_frame(cx);
    })
    .expect("pick up");
    println!("pick a bed up + frame: {:?}", t.elapsed());
    let mut steps = Vec::new();
    let mut moved = 0;
    for k in 1..=12 {
        let to = point(start.x, start.y - px(2. * dy * k as f32));
        let before = cx
            .update_window(handle, |_, _, cx| {
                shell.read(cx).garden_view().map(|v| v.cells()[top])
            })
            .expect("cells");
        let t = Instant::now();
        cx.update_window(handle, |_, window, cx| {
            shell.update(cx, |shell, cx| shell.garden_carry(to, rem, cx));
            window.render_frame(cx);
        })
        .expect("carry");
        steps.push(t.elapsed());
        let after = cx
            .update_window(handle, |_, _, cx| {
                shell.read(cx).garden_view().map(|v| v.cells()[top])
            })
            .expect("cells");
        moved += usize::from(before != after);
    }
    println!(
        "carry step + frame: median {:?}, worst {:?} ({moved} of 12 steps moved the bed)",
        median(steps.clone()),
        steps.iter().max().expect("steps")
    );
    let _ = dx;
    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| assert!(shell.garden_drop(rem, cx)));
        window.render_frame(cx);
    })
    .expect("drop");
    println!(
        "drop + frame (re-centre, queue the save): {:?}",
        t.elapsed()
    );
    cx.run_until_parked();
    println!("RssAnon at the end: {} KiB", rss_anon_kib());
}
