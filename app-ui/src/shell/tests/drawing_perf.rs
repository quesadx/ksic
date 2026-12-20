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
use app_draw::{Editor, Handle, Mods, Pt};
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
    // What opening does on whichever thread: the parse, then the editor around the scene.
    let t = Instant::now();
    let parsed = app_draw::from_svg(&svg).expect("parses");
    println!("  from_svg alone: {:?}", t.elapsed());
    let t = Instant::now();
    let found = parsed
        .scene
        .elements
        .query(&app_draw::Rect::new(0., 0., 1., 1.))
        .len();
    println!(
        "  first spatial-index query (builds the index): {:?} ({found} found)",
        t.elapsed()
    );
    let t = Instant::now();
    let editor = Editor::new(parsed.scene);
    println!("  Editor::new alone: {:?}", t.elapsed());
    drop(editor);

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
    let measure =
        |cx: &mut TestAppContext, what: &str, step: &mut dyn FnMut(&mut Window, &mut App)| {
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
            shell
                .drawing_editor()
                .expect("open")
                .pan(sign * 40., sign * 15.);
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

    // `op` is the editor call alone, `frame` the frame after it: where each cost sits.
    let split =
        |cx: &mut TestAppContext, op: &mut dyn FnMut(&mut Editor)| -> (Duration, Duration) {
            let mut op_time = Duration::ZERO;
            let t = Instant::now();
            cx.update_window(handle, |_, window, cx| {
                shell.update(cx, |shell, cx| {
                    let t = Instant::now();
                    op(shell.drawing_editor().expect("open"));
                    op_time = t.elapsed();
                    cx.notify();
                });
                window.render_frame(cx);
            })
            .expect("op");
            (op_time, t.elapsed().saturating_sub(op_time))
        };
    let show = |what: &str, (op, frame): (Duration, Duration)| {
        println!("{what}: editor {op:?}, then the frame {frame:?}");
    };
    // The same gesture three ways: everything selected, one shape, and a marquee of about a
    // hundred, each dragged ten moves, released, then undone.
    for (name, how) in [
        ("everything", 0),
        ("one shape", 1),
        ("a marquee of ~100", 2),
    ] {
        // Reset the view so the board fills the pane, and let its tiles settle.
        show(
            &format!("{name}: select"),
            split(cx, &mut |editor| {
                editor.pointer_down(Pt::new(-9000., -9000.), NONE, 1);
                editor.pointer_up(Pt::new(-9000., -9000.), NONE);
                match how {
                    0 => {
                        editor.key("a", Mods { ctrl: true, ..NONE });
                    }
                    1 => {
                        let first = editor
                            .scene()
                            .elements
                            .iter()
                            .find(|e| e.kind == app_draw::Kind::Rect)
                            .map(|e| e.bounds().center())
                            .expect("a rect");
                        let at = editor.view.to_screen(first);
                        editor.pointer_down(at, NONE, 1);
                        editor.pointer_up(at, NONE);
                    }
                    _ => {
                        // A marquee over a hundred or so shapes of the grid.
                        let view = editor.view;
                        let corner = |x: f32, y: f32| view.to_screen(Pt::new(x, y));
                        let (a, b) = (corner(0., 0.), corner(1800., 1300.));
                        editor.pointer_down(a, NONE, 1);
                        editor.pointer_move(b, NONE);
                        editor.pointer_up(b, NONE);
                    }
                }
            }),
        );
        cx.run_until_parked();
        let (inside, corner) = cx
            .update_window(handle, |_, _, cx| {
                shell.update(cx, |shell, _| {
                    let editor = shell.drawing_editor().expect("open");
                    println!("{name}: {} selected", editor.selection.len());
                    let b = editor.selection_bounds().expect("a selection");
                    let se = editor
                        .handles()
                        .into_iter()
                        .find(|(h, _)| *h == Handle::SE)
                        .map(|(_, p)| p)
                        .unwrap_or(Pt::new(b.right(), b.bottom()));
                    (
                        editor.view.to_screen(Pt::new(b.x + 3., b.y + 3.)),
                        editor.view.to_screen(se),
                    )
                })
            })
            .expect("grab points");
        show(
            &format!("{name}: pointer down on it"),
            split(cx, &mut |editor| {
                editor.pointer_down(inside, NONE, 1);
            }),
        );
        let mut ops = Vec::new();
        let mut frames = Vec::new();
        for k in 1..=10 {
            let (op, frame) = split(cx, &mut |editor| {
                editor.pointer_move(Pt::new(inside.x + k as f32 * 3., inside.y + k as f32), NONE);
            });
            ops.push(op);
            frames.push(frame);
        }
        println!(
            "{name}: drag move: editor {:?}, frame {:?} (medians of 10)",
            median(ops),
            median(frames)
        );
        show(
            &format!("{name}: release"),
            split(cx, &mut |editor| {
                editor.pointer_up(Pt::new(inside.x + 30., inside.y + 10.), NONE);
            }),
        );
        cx.run_until_parked();
        show(
            &format!("{name}: second frame after the release"),
            split(cx, &mut |_| {}),
        );
        // Resize from the SE corner (the handles moved with the drag).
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
        split(cx, &mut |editor| {
            editor.pointer_down(corner, NONE, 1);
        });
        let mut ops = Vec::new();
        let mut frames = Vec::new();
        for k in 1..=10 {
            let (op, frame) = split(cx, &mut |editor| {
                editor.pointer_move(Pt::new(corner.x - k as f32 * 2., corner.y - k as f32), NONE);
            });
            ops.push(op);
            frames.push(frame);
        }
        println!(
            "{name}: resize move: editor {:?}, frame {:?} (medians of 10)",
            median(ops),
            median(frames)
        );
        show(
            &format!("{name}: release the resize"),
            split(cx, &mut |editor| {
                editor.pointer_up(Pt::new(corner.x - 20., corner.y - 10.), NONE);
            }),
        );
        cx.run_until_parked();
        show(
            &format!("{name}: undo the resize"),
            split(cx, &mut |editor| editor.undo()),
        );
        show(
            &format!("{name}: undo the move"),
            split(cx, &mut |editor| editor.undo()),
        );
        cx.run_until_parked();
        show(
            &format!("{name}: redo"),
            split(cx, &mut |editor| editor.redo()),
        );
        show(
            &format!("{name}: undo again"),
            split(cx, &mut |editor| editor.undo()),
        );
        cx.run_until_parked();
    }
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
    let png = fs::metadata(temp.path().join("board.png")).map_or(0, |m| m.len());
    println!(
        "PNG written: {png} bytes; RssAnon at the end: {} KiB",
        rss_anon_kib()
    );
}
