//! Measurement, not a gate (M61-005 part 2): the small surfaces, each on a fresh shell of
//! the same 200-note vault with a small calendar. One line each: the call plus its first
//! frame, the steady frame, and one first interaction with its frame. Headless frames, so
//! the time is the app's (element tree, layout, paint), not the GPU's.
//! `cargo test --release -p app-ui --lib small_surfaces_cost -- --ignored --nocapture --test-threads=1`
//! `KSIC_BENCH_RUNS=5` sets how many fresh shells each row takes its median over.

use super::*;
use std::time::{Duration, Instant};

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

fn vault() -> TempDir {
    let temp = tempfile::tempdir().expect("temp vault");
    for n in 0..200 {
        write(
            &temp.path().join(format!("d{}/note-{n}.md", n / 20)),
            &format!(
                "# Note {n}\n\nSome text with a [[Note {}]] link and $x^2$ math.\n\n- one\n- two\n",
                (n + 1) % 200
            ),
        );
    }
    write(&temp.path().join("alpha.md"), "# Alpha\n\nBody text.\n");
    let today = jiff::ZonedDateTime::now().date();
    for n in 0..30 {
        let ymd = (today + jiff::Span::new().days(n))
            .strftime("%Y%m%d")
            .to_string();
        write(
            &temp.path().join(format!("calendar/e{n}.ics")),
            &format!(
                "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//ksic//bench//EN\r\n\
                 BEGIN:VEVENT\r\nUID:e{n}\r\nDTSTAMP:20260101T000000Z\r\nDTSTART:{ymd}T090000\r\n\
                 SUMMARY:Event {n}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
            ),
        );
    }
    temp
}

type Step = dyn Fn(&Entity<Shell>, &mut Window, &mut App);

/// One row: a fresh shell per run (first frame already drawn), then the three timings.
fn surface(
    cx: &mut TestAppContext,
    label: &str,
    runs: usize,
    root: &Path,
    expect: &'static str,
    open: &Step,
    touch: Option<&Step>,
) {
    let mut missing = false;
    let (mut opens, mut steadies, mut touches) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..runs {
        let (handle, shell) = open_shell(Some(root.to_path_buf()), cx);
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| window.render_frame(cx))
            .expect("base frame");
        let opened = cx
            .update_window(handle, |_, window, cx| {
                let t = Instant::now();
                open(&shell, window, cx);
                window.render_frame(cx);
                t.elapsed()
            })
            .expect("open");
        cx.run_until_parked();
        // A row that timed a surface that never opened would be worse than no row.
        missing |= !expect.is_empty()
            && cx
                .update_window(handle, |_, window, cx| {
                    window.render_frame(cx);
                    window.try_find(expect).is_none()
                })
                .expect("find");
        let (steady, touched) = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                let mut frames = Vec::new();
                for _ in 0..5 {
                    let t = Instant::now();
                    window.render_frame(cx);
                    frames.push(t.elapsed());
                }
                let touched = touch.map(|touch| {
                    let t = Instant::now();
                    touch(&shell, window, cx);
                    window.render_frame(cx);
                    t.elapsed()
                });
                (median(frames), touched)
            })
            .expect("steady");
        cx.run_until_parked();
        opens.push(opened);
        steadies.push(steady);
        touches.extend(touched);
    }
    let touched = if touches.is_empty() {
        "-".to_owned()
    } else {
        format!("{:.2?}", median(touches))
    };
    println!(
        "{label:<34}{} first {:>9.2?} (cold {:>9.2?})  steady {:>9.2?}  touch {touched:>9}",
        if missing { " NOT OPEN:" } else { "" },
        median(opens.clone()),
        opens[0],
        median(steadies),
    );
}

#[gpui_kit::test]
#[ignore = "measurement"]
fn small_surfaces_cost(cx: &mut TestAppContext) {
    let runs: usize = std::env::var("KSIC_BENCH_RUNS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(5);
    let temp = vault();
    let root = temp.path();
    let today = jiff::ZonedDateTime::now().date();

    // The reference: the shell with nothing open.
    surface(
        cx,
        "nothing open (reference)",
        runs,
        root,
        "",
        &|_, _, _| {},
        // A key the shell ignores: what the headless harness charges for any key press.
        Some(&|_, window, cx| window.press("f24", cx)),
    );
    surface(
        cx,
        "Home",
        runs,
        root,
        "home",
        &|shell, window, cx| shell.update(cx, |shell, cx| shell.show_home(window, cx)),
        None,
    );
    for (label, menu) in [
        ("File menu", TopMenu::File),
        ("View menu", TopMenu::View),
        ("Settings menu", TopMenu::Settings),
        ("Help menu", TopMenu::Help),
    ] {
        surface(
            cx,
            label,
            runs,
            root,
            "top-menu",
            &move |shell, _, cx| {
                shell.update(cx, |shell, cx| {
                    shell.menu_bar_open = true;
                    shell.toggle_menu(menu, cx)
                })
            },
            None,
        );
    }
    surface(
        cx,
        "Command palette (+ typing \"theme\")",
        runs,
        root,
        "palette",
        &|shell, window, cx| {
            shell.update(cx, |shell, cx| {
                shell.open_palette(PaletteMode::Commands, window, cx)
            })
        },
        Some(&|shell, window, cx| {
            shell.update(cx, |shell, cx| {
                if let Some(palette) = &shell.palette {
                    palette
                        .state
                        .update(cx, |state, cx| state.set_query("theme", window, cx));
                }
            })
        }),
    );
    surface(
        cx,
        "Quick switcher (+ typing \"note 1\")",
        runs,
        root,
        "palette",
        &|shell, window, cx| {
            shell.update(cx, |shell, cx| {
                shell.open_palette(PaletteMode::Notes, window, cx)
            })
        },
        Some(&|shell, window, cx| {
            shell.update(cx, |shell, cx| {
                if let Some(palette) = &shell.palette {
                    palette
                        .state
                        .update(cx, |state, cx| state.set_query("note 1", window, cx));
                }
            })
        }),
    );
    surface(
        cx,
        "Theme picker (+ filter \"nord\")",
        runs,
        root,
        "palette",
        &|shell, window, cx| shell.update(cx, |shell, cx| shell.open_theme_picker(window, cx)),
        Some(&|shell, window, cx| {
            shell.update(cx, |shell, cx| {
                if let Some(palette) = &shell.palette {
                    palette
                        .state
                        .update(cx, |state, cx| state.set_query("nord", window, cx));
                }
            })
        }),
    );
    surface(
        cx,
        "Math form (+ typing a fraction)",
        runs,
        root,
        "math-form",
        &|shell, window, cx| {
            shell.update(cx, |shell, cx| {
                shell.open_note("alpha.md".to_owned(), OpenMode::Replace, window, cx);
            });
            window.render_frame(cx);
            shell.update(cx, |shell, cx| shell.insert_math_command(window, cx))
        },
        Some(&|shell, window, cx| {
            let input = shell
                .read(cx)
                .math_form
                .as_ref()
                .map(|form| form.input.clone());
            if let Some(input) = input {
                input.update(cx, |input, cx| {
                    input.set_value("\\frac{a}{b}+\\sqrt{x}", window, cx)
                });
            }
        }),
    );
    surface(
        cx,
        "Date picker (+ the month grid)",
        runs,
        root,
        "date-picker-panel",
        &move |shell, window, cx| {
            shell.update(cx, |shell, cx| {
                shell.open_date_picker(
                    DatePicker::new(DateTarget::EventDate, "Date", None, today),
                    window,
                    cx,
                )
            })
        },
        Some(&|shell, window, cx| {
            shell.update(cx, |shell, cx| {
                for key in ["down", "down", "down", "enter"] {
                    shell.date_picker_key(key, window, cx);
                }
            })
        }),
    );
    surface(
        cx,
        "Unsaved-changes dialog",
        runs,
        root,
        "close-prompt",
        &|shell, window, cx| {
            shell.update(cx, |shell, cx| {
                shell.open_unsaved_prompt(
                    UnsavedPrompt::Close,
                    "Save changes to alpha.md?".to_owned(),
                    window,
                    cx,
                )
            })
        },
        None,
    );
    surface(
        cx,
        "Welcome guide",
        runs,
        root,
        "welcome-guide",
        &|shell, window, cx| shell.update(cx, |shell, cx| shell.open_welcome(window, cx)),
        None,
    );
    surface(
        cx,
        "Calendar tab (30 events)",
        runs,
        root,
        "calendar",
        &|shell, window, cx| shell.update(cx, |shell, cx| shell.show_calendar(window, cx)),
        Some(&|shell, _, cx| shell.update(cx, |shell, cx| shell.step_calendar(true, cx))),
    );
    surface(
        cx,
        "New event form (+ typing a title)",
        runs,
        root,
        "calendar-editor",
        &|shell, window, cx| {
            shell.update(cx, |shell, cx| {
                shell.show_calendar(window, cx);
                shell.new_calendar_event(window, cx)
            })
        },
        Some(&|shell, window, cx| {
            let title = shell
                .read(cx)
                .calendar_editor
                .as_ref()
                .map(|editor| editor.title.clone());
            if let Some(title) = title {
                title.update(cx, |title, cx| title.set_value("Exam", window, cx));
            }
        }),
    );

    // Settings and keymap: the data paths, with nothing drawn.
    let config = tempfile::tempdir().expect("config");
    let paths = AppPaths::from_dirs(
        config.path().to_path_buf(),
        config.path().join("data"),
        config.path().join("state"),
    );
    let load = {
        let mut times = Vec::new();
        for _ in 0..runs * 20 {
            let t = Instant::now();
            std::hint::black_box(app_runtime::Config::load(&paths));
            times.push(t.elapsed());
        }
        median(times)
    };
    let keymap = app_runtime::Keymap::default();
    let bind = cx.update(|cx| {
        let mut times = Vec::new();
        for _ in 0..runs * 4 {
            let t = Instant::now();
            init(cx, &keymap);
            times.push(t.elapsed());
        }
        median(times)
    });
    println!(
        "{:<34} Config::load {load:>9.2?}   shell::init (bind every key) {bind:>9.2?}",
        "Settings and keymap load"
    );
}
