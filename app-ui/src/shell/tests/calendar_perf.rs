//! Measurement, not a gate (M61-005 part 1): the calendar from the `.ics` files to the frame.
//! A deterministic vdir of one-off events and recurring series (daily, weekly, monthly, yearly,
//! with exceptions, moved instances and alarms), one big `.ics` to import, and one file that
//! holds many series.
//! `cargo test --release -p app-ui --lib calendar_scale_cost -- --ignored --nocapture --test-threads=1`
//! `KSIC_BENCH_EVENTS=300,5000` sets the one-off events (series are a tenth of it);
//! `KSIC_BENCH_RUNS=5` sets the repeat count.

use super::*;
use app_calendar::{CalendarFile, CalendarStore};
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

/// One VEVENT body for series `n` (a repeat rule picked by `n`), relative to `today`.
fn series_body(n: usize, today: jiff::civil::Date, uid: &str) -> String {
    let start = today
        .checked_sub(jiff::Span::new().days((n % 400) as i64))
        .expect("start");
    let ymd = start.strftime("%Y%m%d");
    let hour = 7 + n % 12;
    let rule = match n % 5 {
        0 => "FREQ=DAILY".to_string(),
        1 => "FREQ=WEEKLY;BYDAY=MO,WE,FR".to_string(),
        2 => "FREQ=MONTHLY;BYMONTHDAY=1,15".to_string(),
        3 => "FREQ=YEARLY".to_string(),
        _ => "FREQ=DAILY;INTERVAL=2;COUNT=200".to_string(),
    };
    let zone = match n % 3 {
        0 => format!("DTSTART:{ymd}T{hour:02}0000Z\r\n"),
        1 => format!("DTSTART;TZID=Europe/Madrid:{ymd}T{hour:02}0000\r\n"),
        _ => format!("DTSTART:{ymd}T{hour:02}0000\r\n"),
    };
    let alarm = if n.is_multiple_of(4) {
        "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nDESCRIPTION:Soon\r\nEND:VALARM\r\n"
    } else {
        ""
    };
    format!(
        "BEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20260101T000000Z\r\n{zone}\
         DTEND{}\r\nRRULE:{rule}\r\nEXDATE:{ymd}T{hour:02}0000\r\n\
         SUMMARY:Series {n}\r\nCATEGORIES:course{}\r\nLOCATION:Room {}\r\n\
         X-SIC-LINK:notes/course-{}.md\r\nX-ZZ-KEEP:keep me {n}\r\n{alarm}END:VEVENT\r\n",
        zone.trim_start_matches("DTSTART")
            .replace(&format!("T{hour:02}0000"), &format!("T{:02}0000", hour + 1)),
        n % 9,
        n % 40,
        n % 30,
    )
}

fn one_off_body(n: usize, today: jiff::civil::Date, uid: &str) -> String {
    let day = today
        .checked_add(jiff::Span::new().days((n % 1000) as i64 - 500))
        .expect("day");
    let ymd = day.strftime("%Y%m%d");
    let hour = 7 + n % 12;
    let when = match n % 4 {
        0 => format!("DTSTART;VALUE=DATE:{ymd}\r\n"),
        1 => format!(
            "DTSTART:{ymd}T{hour:02}3000Z\r\nDTEND:{ymd}T{:02}3000Z\r\n",
            hour + 1
        ),
        2 => format!("DTSTART;TZID=Europe/Madrid:{ymd}T{hour:02}0000\r\nDURATION:PT1H\r\n"),
        _ => format!("DTSTART:{ymd}T{hour:02}0000\r\n"),
    };
    let alarm = if n.is_multiple_of(5) {
        "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\n"
    } else {
        ""
    };
    format!(
        "BEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20260101T000000Z\r\n{when}\
         SUMMARY:Event {n}\r\nCATEGORIES:course{}\r\nX-ZZ-KEEP:keep me {n}\r\n{alarm}END:VEVENT\r\n",
        n % 9
    )
}

fn wrap(body: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//ksic//bench//EN\r\n{body}END:VCALENDAR\r\n"
    )
}

/// A vdir of `events` one-off files and `events / 10` series files (every ninth series also
/// has a moved instance in its file).
fn write_vdir(root: &Path, events: usize, today: jiff::civil::Date) {
    for n in 0..events {
        let uid = format!("one-{n}@bench");
        write(
            &root.join(format!("calendar/one-{n}.ics")),
            &wrap(&one_off_body(n, today, &uid)),
        );
    }
    for n in 0..events / 10 {
        let uid = format!("series-{n}@bench");
        let mut body = series_body(n, today, &uid);
        if n.is_multiple_of(9) {
            let day = today.strftime("%Y%m%d");
            body.push_str(&format!(
                "BEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20260101T000000Z\r\n\
                 RECURRENCE-ID:{day}T090000\r\nDTSTART:{day}T100000\r\nSUMMARY:Moved {n}\r\nEND:VEVENT\r\n"
            ));
        }
        write(&root.join(format!("calendar/series-{n}.ics")), &wrap(&body));
    }
}

#[gpui_kit::test]
#[ignore = "measurement"]
fn calendar_scale_cost(cx: &mut TestAppContext) {
    let sizes: Vec<usize> = std::env::var("KSIC_BENCH_EVENTS")
        .map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect())
        .unwrap_or_else(|_| vec![300, 5_000]);
    let runs: usize = std::env::var("KSIC_BENCH_RUNS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(5);
    let today = jiff::ZonedDateTime::now().date();
    for events in sizes {
        let temp = tempfile::tempdir().expect("temp vault");
        write(&temp.path().join("note.md"), "# Note\n");
        write_vdir(temp.path(), events, today);
        let root = temp.path().join(calendar_view::CALENDAR_DIR);
        let store = CalendarStore::create(&root).expect("store");
        let names = store.list_calendars().expect("names");
        println!(
            "\n== {events} one-off events + {} series ({} files)",
            events / 10,
            names.len()
        );

        let rss0 = rss_anon_kib();
        let loaded = calendar_view::load(&root).expect("load");
        let rss1 = rss_anon_kib();
        println!(
            "load (read, expand, collect)    {:>10.2?} ({} items, {} warnings)",
            repeat(runs, || calendar_view::load(&root).expect("load")),
            loaded.items.len(),
            loaded.warnings.len()
        );
        println!(
            "RssAnon after one load (first, in a fresh process) {:>7} KiB (+{} KiB)",
            rss1,
            rss1.saturating_sub(rss0)
        );
        println!(
            "list_calendars                  {:>10.2?}",
            repeat(runs, || store.list_calendars().expect("list"))
        );
        println!(
            "read + parse every file         {:>10.2?}",
            repeat(runs, || names
                .iter()
                .filter_map(|n| store.read_calendar(n).ok())
                .count())
        );
        let stored: Vec<_> = names
            .iter()
            .filter_map(|n| store.read_calendar(n).ok())
            .collect();
        println!(
            "occurrences() of every file     {:>10.2?}",
            repeat(runs, || stored
                .iter()
                .map(|s| s.calendar.occurrences().len())
                .sum::<usize>())
        );
        println!(
            "events() decode of every file   {:>10.2?}",
            repeat(runs, || stored
                .iter()
                .map(|s| s.calendar.events().count())
                .sum::<usize>())
        );

        println!(
            "reminders::scan (every 30 s)    {:>10.2?}",
            repeat(runs, || crate::reminders::scan(
                &root,
                jiff::Timestamp::now()
            )
            .len())
        );
        let now = jiff::ZonedDateTime::now().datetime();
        println!(
            "events_on one day               {:>10.2?}",
            repeat(runs * 20, || loaded.events_on(today).count())
        );
        println!(
            "next_per_event                  {:>10.2?}",
            repeat(runs * 20, || loaded.next_per_event(now, |_| true).len())
        );
        println!(
            "event_count / categories        {:>10.2?} / {:.2?}",
            repeat(runs * 20, || loaded.event_count()),
            repeat(runs * 20, || loaded.categories().len())
        );
        drop((loaded, stored));

        // The frame, through the real shell: open the vault, the calendar tab and let the
        // background load land.
        let (handle, shell) = open_shell(Some(temp.path().to_path_buf()), cx);
        cx.run_until_parked();
        let rss_shell = rss_anon_kib();
        let t = Instant::now();
        open_calendar(handle, cx);
        println!("open the tab and load (settled) {:>10.2?}", t.elapsed());
        println!(
            "RssAnon with the calendar open  {:>7} KiB (+{} KiB)",
            rss_anon_kib(),
            rss_anon_kib().saturating_sub(rss_shell)
        );
        let first = cx
            .update_window(handle, |_, window, cx| {
                let t = Instant::now();
                window.render_frame(cx);
                t.elapsed()
            })
            .expect("first frame");
        println!("first frame                     {first:>10.2?}");
        let steady = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                repeat(runs * 4, || window.render_frame(cx))
            })
            .expect("steady");
        println!("steady month frame              {steady:>10.2?}");
        // The same frame with nothing on the grid or in the Day panel: what the events add.
        let empty = cx
            .update_window(handle, |_, window, cx| {
                shell.update(cx, |s, cx| s.move_calendar_day(20_000, cx));
                window.render_frame(cx);
                let d = repeat(runs * 4, || window.render_frame(cx));
                shell.update(cx, |s, cx| s.calendar_today(cx));
                window.render_frame(cx);
                d
            })
            .expect("empty");
        println!("steady month frame, no events   {empty:>10.2?}");
        let step = cx
            .update_window(handle, |_, window, cx| {
                repeat(runs * 4, || {
                    shell.update(cx, |s, cx| s.step_calendar(true, cx));
                    window.render_frame(cx);
                })
            })
            .expect("step");
        println!("next month (+ frame)            {step:>10.2?}");
        let day = cx
            .update_window(handle, |_, window, cx| {
                repeat(runs * 4, || {
                    shell.update(cx, |s, cx| s.move_calendar_day(1, cx));
                    window.render_frame(cx);
                })
            })
            .expect("day");
        println!("next day (+ frame)              {day:>10.2?}");
        let week = cx
            .update_window(handle, |_, window, cx| {
                shell.update(cx, |s, cx| s.set_calendar_span(CalendarSpan::Week, cx));
                window.render_frame(cx);
                repeat(runs * 4, || window.render_frame(cx))
            })
            .expect("week");
        println!("steady week frame               {week:>10.2?}");
        cx.update_window(handle, |_, window, cx| {
            shell.update(cx, |s, cx| s.set_calendar_span(CalendarSpan::Month, cx));
            window.render_frame(cx);
        })
        .expect("back to month");

        // Home reads the same data on every open.
        let reload = cx
            .update_window(handle, |_, window, cx| {
                repeat(runs, || {
                    shell.update(cx, |s, cx| s.load_calendar(window, cx));
                })
            })
            .expect("reload");
        println!("load_calendar call on the UI    {reload:>10.2?}");
        cx.run_until_parked();
    }
}

#[test]
#[ignore = "measurement"]
fn calendar_file_scale_cost() {
    let runs: usize = std::env::var("KSIC_BENCH_RUNS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(5);
    let today = jiff::ZonedDateTime::now().date();
    let sizes: Vec<usize> = std::env::var("KSIC_BENCH_FILE_EVENTS")
        .map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect())
        .unwrap_or_else(|_| vec![500, 5_000]);
    for events in sizes {
        println!("\n== one .ics of {events} events, a fifth of them series");
        let mut body = String::new();
        for n in 0..events {
            let uid = format!("big-{n}@bench");
            if n.is_multiple_of(5) {
                body.push_str(&series_body(n, today, &uid));
            } else {
                body.push_str(&one_off_body(n, today, &uid));
            }
        }
        let text = wrap(&body);
        println!(
            "size                            {:>7} KiB",
            text.len() / 1024
        );
        println!(
            "parse                           {:>10.2?}",
            repeat(runs, || CalendarFile::parse(&text).expect("parse"))
        );
        let file = CalendarFile::parse(&text).expect("parse");
        println!(
            "to_ical                         {:>10.2?}",
            repeat(runs, || file.to_ical().len())
        );
        println!(
            "events() decode                 {:>10.2?}",
            repeat(runs, || file.events().count())
        );
        println!(
            "occurrences() (many series)     {:>10.2?} ({} occurrences)",
            repeat(runs.min(3), || file.occurrences().len()),
            file.occurrences().len()
        );
        // What `calendar_view::load` asks for: each series stops at the end of the window.
        let stop = today + jiff::Span::new().years(2) + jiff::Span::new().days(2);
        println!(
            "occurrences_until (what load runs){:>9.2?} ({} occurrences)",
            repeat(runs.min(3), || file.occurrences_until(|_| stop).len()),
            file.occurrences_until(|_| stop).len()
        );

        let temp = tempfile::tempdir().expect("temp");
        let source = temp.path().join("big.ics");
        write(&source, &text);
        let mut imports = Vec::new();
        for run in 0..runs.min(3) {
            let store =
                CalendarStore::create(temp.path().join(format!("cal-{run}"))).expect("store");
            let t = Instant::now();
            let report = app_calendar::import_file(&store, &source).expect("import");
            imports.push(t.elapsed());
            assert_eq!(report.resources, events);
        }
        println!("import into an empty calendar   {:>10.2?}", median(imports));
        let store = CalendarStore::open(temp.path().join("cal-0")).expect("store");
        println!(
            "import again (all duplicates)   {:>10.2?}",
            repeat(runs.min(3), || app_calendar::import_file(&store, &source)
                .expect("import")
                .skipped
                .len())
        );
        let mut exports = Vec::new();
        for run in 0..runs.min(3) {
            let target = temp.path().join(format!("out-{run}.ics"));
            let t = Instant::now();
            app_calendar::export_file(&store, &target).expect("export");
            exports.push(t.elapsed());
        }
        println!("export every resource           {:>10.2?}", median(exports));
    }
}
