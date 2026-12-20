//! Measurement, not a gate (M61-006 part 2): a big drawing, opened, panned, zoomed, dragged,
//! resized, undone and exported. One size per process, so the `RssAnon` rows are first-load
//! figures; frames are the headless harness (element tree, layout and paint into a scene,
//! not the GPU), and the test scheduler runs background work (tile renders) inline, so a
//! "settled" figure is the sum of the work, not a UI-thread freeze.
//!
//! ```text
//! DUMP_DIR=/tmp/ksic-draw KSIC_BENCH_SHAPES=1000,10000,50000 \
//!   cargo test --release -p app-draw --test bench write_fixtures -- --ignored --nocapture
//! KSIC_BENCH_DRAWINGS=/tmp/ksic-draw KSIC_BENCH_SHAPES=10000 \
//!   cargo test --release -p app-ui --lib drawing_scale_cost -- --ignored --nocapture --test-threads=1
//! ```

use super::*;
use app_draw::{Handle, Mods, Pt};
use std::time::{Duration, Instant};

const NONE: Mods = Mods {
    shift: false,
    ctrl: false,
    alt: false,
};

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

#[gpui_kit::test]
#[ignore = "measurement"]
fn drawing_scale_cost(cx: &mut TestAppContext) {
    let dir = std::env::var("KSIC_BENCH_DRAWINGS").expect("KSIC_BENCH_DRAWINGS=<dir of s<N>.svg>");
    let n: usize = std::env::var("KSIC_BENCH_SHAPES")
        .ok()
        .and_then(|v| v.parse().ok())
        .expect("KSIC_BENCH_SHAPES=<one size>");
    let svg = app_core::fs::read_to_string(format!("{dir}/s{n}.svg")).expect("the fixture");
    let temp = tempfile::tempdir().expect("vault");
    write(&temp.path().join("board.svg"), &svg);
    write(&temp.path().join("note.md"), "# note\n");
    let (handle, shell) = open_shell(Some(temp.path().to_path_buf()), cx);
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .expect("home");
    let rss_start = rss_anon_kib();
    println!("{n} shapes, {} bytes of SVG", svg.len());

    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| shell.open_drawing("board.svg", window, cx));
    })
    .expect("open");
    cx.run_until_parked();
    println!("open (read, parse, editor, parked): {:?}", t.elapsed());
    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .expect("first frame");
    println!("first frame (fit, tiles queued): {:?}", t.elapsed());
    let t = Instant::now();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .expect("settle");
    println!("tiles settled + frame: {:?}", t.elapsed());
    println!(
        "RssAnon: {rss_start} KiB before, {} KiB with the drawing open",
        rss_anon_kib()
    );

    let runs = 20;
    let measure = |cx: &mut TestAppContext, what: &str, step: &mut dyn FnMut(&mut Window, &mut App)| {
        let mut times = Vec::new();
        for _ in 0..runs {
            let t = Instant::now();
            cx.update_window(handle, |_, window, cx| {
                step(window, cx);
                window.render_frame(cx);
            })
            .expect("step");
            times.push(t.elapsed());
        }
        let worst = *times.iter().max().expect("runs");
        println!("{what}: median {:?}, worst {worst:?}", median(times));
    };
    measure(cx, "steady frame", &mut |_, _| {});
    let mut k = 0;
    measure(cx, "pan 40 px + frame", &mut |_, cx| {
        k += 1;
        let sign = if k % 2 == 0 { 1. } else { -1. };
        shell.update(cx, |shell, cx| {
            shell.drawing_editor().expect("open").pan(sign * 40., sign * 15.);
            cx.notify();
        });
    });
    cx.run_until_parked();
    let mut k = 0;
    measure(cx, "zoom step 1.25x + frame", &mut |_, cx| {
        k += 1;
        let factor = if k % 2 == 0 { 0.8 } else { 1.25 };
        shell.update(cx, |shell, cx| {
            shell
                .drawing_editor()
                .expect("open")
                .zoom_at(Pt::new(400., 300.), factor);
            cx.notify();
        });
    });
    let t = Instant::now();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .expect("settle");
    println!("tiles after the zooms settled: {:?}", t.elapsed());

    // Select everything, drag it, resize it from the corner, undo both.
    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| {
            let editor = shell.drawing_editor().expect("open");
            editor.key("a", Mods { ctrl: true, ..NONE });
            cx.notify();
        });
        window.render_frame(cx);
    })
    .expect("select all");
    println!("select all + frame: {:?}", t.elapsed());
    let grab = cx
        .update_window(handle, |_, _, cx| {
            shell.update(cx, |shell, _| {
                let editor = shell.drawing_editor().expect("open");
                let b = editor.selection_bounds().expect("a selection");
                let inside = Pt::new(b.x + 5., b.y + 5.);
                let se = editor
                    .handles()
                    .into_iter()
                    .find(|(h, _)| *h == Handle::SE)
                    .map(|(_, p)| p)
                    .expect("SE handle");
                (editor.view.to_screen(inside), editor.view.to_screen(se))
            })
        })
        .expect("grab points");
    let (inside, corner) = grab;
    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| {
            shell.drawing_editor().expect("open").pointer_down(inside, NONE, 1);
            cx.notify();
        });
        window.render_frame(cx);
    })
    .expect("down");
    println!("pointer down on the selection + frame: {:?}", t.elapsed());
    let mut k = 0;
    measure(cx, "drag the selection (pointer move + frame)", &mut |_, cx| {
        k += 1;
        shell.update(cx, |shell, cx| {
            shell
                .drawing_editor()
                .expect("open")
                .pointer_move(Pt::new(inside.x + k as f32 * 3., inside.y + k as f32), NONE);
            cx.notify();
        });
    });
    let t = Instant::now();
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| {
            let editor = shell.drawing_editor().expect("open");
            editor.pointer_up(Pt::new(inside.x + 63., inside.y + 21.), NONE);
            cx.notify();
        });
        window.render_frame(cx);
    })
    .expect("up");
    println!("release + frame: {:?}", t.elapsed());
    cx.run_until_parked();
    let corner = cx
        .update_window(handle, |_, _, cx| {
            shell.update(cx, |shell, _| {
                let editor = shell.drawing_editor().expect("open");
                editor
                    .handles()
                    .into_iter()
                    .find(|(h, _)| *h == Handle::SE)
                    .map(|(_, p)| editor.view.to_screen(p))
                    .unwrap_or(corner)
            })
        })
        .expect("corner");
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| {
            shell.drawing_editor().expect("open").pointer_down(corner, NONE, 1);
            cx.notify();
        });
        window.render_frame(cx);
    })
    .expect("down at the corner");
    let mut k = 0;
    measure(cx, "resize the selection (pointer move + frame)", &mut |_, cx| {
        k += 1;
        shell.update(cx, |shell, cx| {
            shell
                .drawing_editor()
                .expect("open")
                .pointer_move(Pt::new(corner.x - k as f32 * 2., corner.y - k as f32), NONE);
            cx.notify();
        });
    });
    cx.update_window(handle, |_, window, cx| {
        shell.update(cx, |shell, cx| {
            shell
                .drawing_editor()
                .expect("open")
                .pointer_up(Pt::new(corner.x - 41., corner.y - 21.), NONE);
            cx.notify();
        });
        window.render_frame(cx);
    })
    .expect("release");
    cx.run_until_parked();
    for what in ["undo the resize + frame", "undo the move + frame"] {
        let t = Instant::now();
        cx.update_window(handle, |_, window, cx| {
            shell.update(cx, |shell, cx| {
                shell.drawing_editor().expect("open").undo();
                cx.notify();
            });
            window.render_frame(cx);
        })
        .expect("undo");
        println!("{what}: {:?}", t.elapsed());
    }
    cx.run_until_parked();
    println!("RssAnon after the edits: {} KiB", rss_anon_kib());

    // Exports. SVG is the model's own writer; PNG renders the SVG through the SVG renderer
    // on the UI thread today, and writes a file beside the drawing.
    let t = Instant::now();
    let out = cx
        .update_window(handle, |_, _, cx| {
            shell.update(cx, |shell, _| {
                let editor = shell.drawing_editor().expect("open");
                app_draw::to_svg_with(
                    editor.scene(),
                    &app_draw::ExportOptions {
                        scale: 2,
                        background: app_draw::ExportBackground::White,
                        selection: None,
                    },
                )
                .len()
            })
        })
        .expect("svg");
    println!("export SVG (to_svg_with): {:?} ({out} bytes)", t.elapsed());
    let t = Instant::now();
    cx.update_window(handle, |_, _, cx| {
        shell.update(cx, |shell, cx| shell.export_drawing_png(cx));
    })
    .expect("png");
    println!("export PNG (call, UI thread): {:?}", t.elapsed());
    cx.run_until_parked();
    let png = std::fs::metadata(temp.path().join("board.png")).map_or(0, |m| m.len());
    println!("PNG written: {png} bytes; RssAnon at the end: {} KiB", rss_anon_kib());
}
