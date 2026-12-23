# ksic — plan

## Where we are

**0.1.6-preview is released** ([M63-006](tasks/M63-006-release-0.1.6.md), PERFORMANCE.md Run 31): the Calendar release (events that span
days, a date jump, double-click to add, span bars on fixed lanes, cells that hold what fits, small windows and every theme, the menu
strip that stays out, the Garden wind floor); start, memory and CPU unchanged.

0.1.5-preview ([M62-001](tasks/M62-001-release-0.1.5.md), Run 30) was the performance campaign.
It follows 0.1.4-preview ([M57-001](tasks/M57-001-release-0.1.4.md): 375 themes and the instant picker, 61 ms to first
frame, 9.9 MB idle, Run 22). The campaign: M61-001 took the start to 37 ms and 9.3 MB (Run 24), M61-009 cut a large note's memory by half (RAM.md Run 17) and M61-002 halved the first index of a 5,000-note vault (Run 26); M61-005 made a calendar's load 25x and its reminder poll 65x cheaper (Run 27); M61-006 made a Garden carry step 31x and a first layout 5x to 80x cheaper, took 22 MB off its first open at 50,000 notes,
moved a big drawing's export off the UI thread (2.5 s to 8 ms) and fixed a PDF cache livelock (Run 28); M61-011 cut the web bundle by 45% and put every number behind `scripts/budget.sh` (Run 29). Ships
as a Nix build and a Flatpak ([M46-001](tasks/M46-001-release-packaging.md)).

ksic is notes, a plain `.ics` calendar whose events link to notes, the Garden, drawings,
math and a native PDF viewer (projects, tasks and capture were cut, D-0064). Tabs split
and tear off into windows (M48, M50). Per-phase detail is in the History table and each
task file.

**The web build is a demo** (M34-001 to M34-004, M34-008 done): the same app in the browser,
compiled to WebAssembly, on the sample vault in memory. Nextcloud is not planned
([D-0072](decisions/0072-nextcloud-not-planned.md)); a later "connect to a remote vault"
with options is wanted but undecided. M34-005 to M34-007 are shelved; the WIP is on
`task/M34-005-web-webdav-vault` in its own worktree. All remote sync stays dormant (D-0034).

`./scripts/status.sh` is the live board; this file holds only what it cannot.

## Next

**Campaign, first: ultra performance** (the user's priority, 2026-12-19). The focus is three
headline goals: **the fastest to open, the lightest on RAM, the lightest on CPU**, pushed as
far as our own numbers go (no benchmarking of other apps, the user, 2026-12-19; M59-001 closed
with the scenario harness only). Six sessions, each one task, in this order. Every part gets a
measured before and after and a budget: beat today's number, or say why it cannot. Nothing else
starts until all six are done or blocked. Gate: every surface has a budget and a run, and
the three claims are proven or dropped.

**Ultra rule.** No task stops at micro-tuning. If a budget cannot be met inside the current
stack, the task measures a prototype and writes a `proposed` decision record (a stack change
needs the user's sign-off) instead of closing, and lists every idea tried and rejected with
its number. A part that runs long is finished as far as it got and the rest is filed as a
new `todo` task.

1. [M61-001](tasks/M61-001-start-and-cpu.md) — **done**: start 59 -> 37 ms (D-0073). Left over: [M61-015](tasks/M61-015-start-vulkan-overlap.md) (start) and [M61-016](tasks/M61-016-cpu-in-use.md) (CPU in use), taken after M61-009.
2. [M61-009](tasks/M61-009-memory-and-gpu.md) — **done, no goal row met**: a 1 MB note opens at
   +46 MB (unique lines; was +97) and +32 MB (repeated lines; was +42), its keystroke -11%; idle stays
   9.3 MB (the driver is 4 MB of it, RAM.md Run 17). Left over: [M61-017](tasks/M61-017-large-note-dense-channels.md)
   (per-frame row vectors), [M61-018](tasks/M61-018-first-frame-elements.md) (first-frame element tree),
   [M61-019](tasks/M61-019-cpu-raster-prototype.md) (binary text order, driver-free renderer), and
   [D-0074](decisions/0074-trim-the-heap-after-large-notes.md) (`proposed`: one `unsafe` `malloc_trim`)
   waiting for the user.
   **M61-017 done** (2026-12-23, PERFORMANCE.md Run 32, RAM.md Run 22): a 1 MB note's steady frame 6.7 -> 0.8 ms,
   its keystroke 23.8 -> 20.2 ms, its memory -12 to -15%; [M61-020](tasks/M61-020-incremental-shaping.md) is unblocked.
3. [M61-002](tasks/M61-002-daily-use-paths.md) — **done, partly**: the first index is -50% (5,000 notes) / -30% (50,000:
   67 s), a watcher batch -50%, a no-change rescan -28% (one `INSERT OR REPLACE` was 3.7 s of 5.8 s); the editor
   (linear in the note, no hot spot) and search did not move, the tree and tabs are under a frame at 50,000 notes.
   Left over: [M61-020](tasks/M61-020-incremental-shaping.md) (editor keystroke proportional to the edit),
   [M61-021](tasks/M61-021-vault-walk-off-the-ui-thread.md), [M61-022](tasks/M61-022-first-index-at-50k.md),
   [M61-023](tasks/M61-023-many-open-tabs.md); **M50-002 was not started** (still `todo`, see below).
4. [M61-005](tasks/M61-005-calendar-and-small-surfaces.md) — **done**: a calendar's load and the 30-second
   reminder poll cost 25x and 65x less (330 files: 277 -> 10 ms and 276 -> 4 ms; 5,500 files: 4.7 s -> 0.2 s and
   4.6 s -> 69 ms) and hold 5-7x less heap (+5.5 -> +0.8 MB; +71.5 -> +13.7 MB; in the app a 330-file calendar went 17.4 -> 10.3 MB and 920 -> 70 ms of start CPU); every small surface
   (Home, menus, palette, picker, math, dialogs, welcome, forms) opens and answers inside one frame, so none
   changed (PERFORMANCE.md Run 27, RAM.md Run 19). Left over: [M61-024](tasks/M61-024-ics-import-off-the-ui-thread.md)
   (import blocks the window), [M61-025](tasks/M61-025-day-list-with-hundreds-of-events.md) (170 events on one day),
   [M61-026](tasks/M61-026-calendar-skip-unchanged-files.md) (stat instead of parse),
   [M61-027](tasks/M61-027-theme-picker-first-frame.md) (picker open 9 ms, was 5).
5. [M61-006](tasks/M61-006-garden-drawings-pdf.md) — **done**: Garden (M37-011 closed, M37-013 done): a carry step
   781 -> 25 ms at 50,000 notes (11.7 -> 3.1 ms at 5,000), a first layout 6.4 s -> 80 ms, the world 22 MB lighter at 50,000
   notes; drawings: PNG/SVG export and the parse off the UI thread (PNG call 2.5 s -> 8 ms); PDF: a cache livelock when two
   zoomed-in pages are on screen, fixed (a 200-slide deck never finished zooming; Run 28, RAM.md Run 20). Left over:
   [M61-028](tasks/M61-028-garden-carry-wood.md) (the wood on a 50,000-note carry), [M61-029](tasks/M61-029-drawing-frames-without-tiles.md)
   (frames with no tiles after a drag, undo or zoom on a big board), [M61-030](tasks/M61-030-pdf-file-held-while-hidden.md)
   (a hidden big PDF holds its file).
6. [M61-011](tasks/M61-011-web-and-gate.md) — **done**: the web bundle 45.0 -> 24.9 MB (brotli 9.6 -> 7.2 MB, a cold
   load at 10 Mbit/s 9.1 -> 6.6 s, renderer memory -110 MB), and `scripts/budget.sh` holds every headline number behind a
   budget (PERFORMANCE.md "Budgets", Run 29). Left over: [M61-031](tasks/M61-031-web-bundle-dependency-weight.md).
   **The six campaign tasks are done.** Misses stay filed with numbers (M61-017 to M61-031); the claims in the README remain measured numbers only.

**Next release (0.1.7-preview), before any feature:** [M62-002](tasks/M62-002-release-0.1.6-big-scale.md) closes the four
50,000-scale limits named in 0.1.5's release note (the Garden carry [M61-028](tasks/M61-028-garden-carry-wood.md), the drawing
frames [M61-029](tasks/M61-029-drawing-frames-without-tiles.md), the first index [M61-022](tasks/M61-022-first-index-at-50k.md), the hidden
PDF [M61-030](tasks/M61-030-pdf-file-held-while-hidden.md)) and releases.

Then, in this order:

1. [M59-002](tasks/M59-002-mcp-server.md) — `ksic mcp`, the vault as a local MCP server (ADR first).
2. [M59-003](tasks/M59-003-garden-export-recap.md) — export the Garden as an image, and a semester recap.
3. [M59-004](tasks/M59-004-pdf-quote-to-note.md) — PDF text selection and quote to note.
4. [M60-001](tasks/M60-001-windows-build.md) — Windows build.
5. [M60-002](tasks/M60-002-macos-build.md) — macOS build.

UI consistency (the user, 2026-12-23): [M66-001](tasks/M66-001-ui-consistency-pass.md) **done**, a walk of every
surface under Xephyr: a stale word count on drawing tabs, plurals, the theme guide's wrapped keys, even menu gaps, a View
menu in the rail's order with Garden, About under Help, 14px Legend buttons, aligned all-day titles and a tab menu that
read the previous tab. Follow-up [M66-002](tasks/M66-002-editor-square-corners.md) (the Live editor's rounded tables,
code and callouts; a vendored-crate patch, needs the user's sign-off first).
[M66-004](tasks/M66-004-garden-flat-bloom-clouds.md) **done**: the Garden in flat fills (no lit copies on heads, one
leaf green, opaque flat trees on bark trunks), shadows darker than the ground at every hour (they were pale pools on
a dark theme), overlaps that merge instead of cutting holes, a soft bloom on fresh flowers and cloud shadows drifting
with the wind; a Garden frame got 5-7% cheaper (PERFORMANCE.md Run 33).

Calendar ([M63-001](tasks/M63-001-calendar-polish.md) done: end dates, date jump, double-click to add, icons for repeats, bands for spans): follow-ups [M63-002](tasks/M63-002-repeat-end-and-interval.md) (repeat end and interval) and [M63-003](tasks/M63-003-week-time-grid.md) (time-grid Week view), not scheduled.

Code blocks that run (Python first, Jupyter-like, behind a per-vault trust), not scheduled until the user signs off
[D-0075](decisions/0075-run-code-blocks-behind-vault-trust.md): [M64-001](tasks/M64-001-code-trust.md) (trust gate and
the performance baseline), [M64-002](tasks/M64-002-code-kernel.md) (kernel),
[M64-003](tasks/M64-003-run-ui.md) (Run chip, trust dialog, output panel),
[M64-004](tasks/M64-004-run-performance-gate.md) (budgets; nothing ships before it),
[M64-005](tasks/M64-005-run-outputs-and-figures.md) (saved outputs, figures, tables),
[M64-006](tasks/M64-006-inline-output-spike.md) (spike: inline output).

Open tasks not chosen (kept as `todo`, no order): [M30-009](tasks/M30-009-audit-follow-ups.md),
[M38-001](tasks/M38-001-flatpak-test-build.md) (the Flatpak already ships; close it),
[M61-014](tasks/M61-014-editor-page-up-down.md) (Page Up/Down do nothing in the editor).
[M50-002](tasks/M50-002-split-tearoff-swap-motion.md) was meant for M61-002 and is not done: it is a motion feature with its own clock tests, so it stays a `todo` of its own.

Backlog, unscheduled (each needs a task file before work starts):

- Edit one occurrence of a repeating event; edit a series with moved occurrences.
- A time-zone picker for new events.
- Screen-reader text for the editors.
- Exports (HTML, PDF, DOCX, CSV), an updater, AppImage and platform installers.
- Connect the web build to a remote vault, with options; and sync: backend undecided, no
  sync planned (needs a decision record). Shelved: [M34-006](tasks/M34-006-ksic-serve.md) and
  [M34-007](tasks/M34-007-desktop-nextcloud-sync.md). Google Drive and CalDAV: post-v1, decide keep or delete.
- Markdown span highlighter instead of syntect:
  [proposal](archive/spikes/markdown-highlighter.md) (needs an ADR).

## How work is done

- **One task, one file** in `docs/tasks/`, copied from
  [000-template.md](tasks/000-template.md). Frontmatter (`id`, `title`, `phase`,
  `status: todo|doing|blocked|done`, `depends_on`, `branch`) drives
  `./scripts/status.sh`; the body holds goal, scope, acceptance, verification, dated log
  and result.
- **Picking.** The user names a task, or take the lowest `todo` whose `depends_on` are
  `done`. A task fits one session and one mergeable change; split it before starting if
  not.
- **New phase.** When "Next" is empty, write the next batch of task files and list them
  here. A phase is a group of related tasks with a one-line gate; it gets one row in the
  history when done.
- **Budgets.** Every headline number has a budget in [PERFORMANCE.md](PERFORMANCE.md) "Budgets", checked by
  `scripts/budget.sh` (`size` runs in `check.sh`). A release task runs `scripts/budget.sh all` and records the output;
  a change that moves a number records the new measurement and moves the budget in the same task.
- **Decisions** are one file each in [decisions/](decisions/README.md). A stack change
  needs a `proposed` ADR and the user's sign-off first.
- **Bigger plans** that span several tasks may get a file while they run; it moves to
  `archive/plans/` when done.

## History

Every phase below is done. The task files are the evidence.

| Phase | Outcome | Done |
|---|---|---|
| M0 | Dev shell, workspace, GPUI smoke window, quality gates | 2026-11-25 |
| M1 | Headless vault: I/O, Markdown/frontmatter, SQLite + FTS index, CLI | 2026-11-25 |
| M2 | Walking skeleton UI: shell, palette, editor with atomic save, settings | 2026-11-25 |
| M3 | Tasks: parser, toggle, capture, agenda | 2026-11-25 |
| M4 | Calendar: iCalendar model, vdir, views, editor, reminders, ICS; CalDAV (dormant) | 2026-11-25 |
| M5 | Projects and read-only git (board, timeline, forge later removed by M10) | 2026-11-26 |
| M6 | WebDAV/Drive sync, OAuth, keyring (sync dormant since D-0034) | 2026-11-26 |
| M7 | Editor v1: installable build, full-text search, wikilinks and backlinks | 2026-12-07 |
| M8 | Tabs, dirty-state dialogs, vault tree, UI polish, one size scale | 2026-12-11 |
| M9 | Live Preview on zorite, gpui-kit 0.13 / Rust 1.100, setup window | 2026-12-12 |
| M10 | Projects as folders, Tasks pane, due dates, workspace state | 2026-12-10 |
| M11 | Markdown-first surfaces: one Tasks pane, Day list, multi-day events | 2026-12-10 |
| M12 | Course workspace: events link to a vault path | 2026-12-10 |
| M13 | Renames rewrite links | 2026-12-10 |
| M14 | Garden view | 2026-12-10 |
| M15 | Overhaul: tabs for everything, project registry and hub, `.ksic/` storage | 2026-12-12 |
| M16–M24 | Student fit: recurrence, timetable capture, daily notes, templates, image paste, hardening, RAM diet | 2026-12-13 |
| M25–M28 | Isometric garden, finish pass, calendar repeat/reminder, garden polish | 2026-12-14 |
| M29 | Release completeness: data safety and dead ends across the app | 2026-12-14 |
| M30 | Preview release: clean-vault walk, crash safety, odd vaults, Nix install, audits | 2026-12-14 (publish pending) |
| M31 | Docs cleanup: one architecture doc, short plan, archive | 2026-12-14 |
| M32 | Performance run 5 and RAM run 2 (in-use memory -45%); the Garden as a pannable small world | 2026-12-15 |
| M33 | Math: formulas typeset in Live mode; one form to insert and edit them, as LaTeX or Word-style boxes with a gallery (D-0060) | 2026-12-15 |
| M35 | Drawings: SVG files with the scene embedded, `app-draw`, the drawing tab, diagrams (bound arrows, snapping, groups, stencils), drawings in notes, PNG export; M35-009 heavy-board spatial index/raster tiles and Excalidraw-level features (styles, text, arrow types, rotation, clipboard, export, properties panel) | 2026-12-15 |
| M36 | First-run welcome guide: notes, capture, calendar and real garden stages, `welcome-seen` marker, Help replay | 2026-12-15 |
| M37 | In-app window bar on client-side decorations for the workspace and setup windows (D-0063) | 2026-12-15 |
| M39 | Cut projects, tasks and capture: notes, a plain `.ics` calendar with note links, the Garden (D-0064) | 2026-12-16 |
| M40 | Notes reference calendar events | 2026-12-16 |
| M41 | Vault tree type icons, unsupported-file tabs and Show file extensions | 2026-12-16 |
| M42 | Faster start, leaner idle memory, one precompiled shader module | 2026-12-16 |
| M43 | Dialog form standard: required marks, disabled primaries, fixed sentence errors | 2026-12-16 |
| M44 | Sidebar drag-to-move, drag preview motion, edge autoscroll and fluid tree scrolling | 2026-12-16 |
| M45 | Math form polish: required field labels, dialog role, scale tokens | 2026-12-16 |
| M46 | Release packaging for non-NixOS hosts (Flatpak) | 2026-12-16 |
| M47 | PDF viewer: lazy hayro rendering, bounded cache, fit width, zoom and page indicator (D-0068) | 2026-12-16 |
| M48 | Split view, tab drag between panes and tear-off windows | 2026-12-16 |
| M49 | PDF viewer and tab drag performance pass: streamed page jobs, visible-only caches, carried tear-off state, background workspace saves | 2026-12-16 |
| M50 | Tab strip, split pane and drop motion on one figure | 2026-12-16 |
| M51 | Open a note and repaint it faster; the editor's per-row memory | 2026-12-17 |
| M52 | GPU blocks, shaping cache and cheaper keystrokes in large notes | 2026-12-17 |
| M53 | Ultra-lightweight pass: 9.8 MB idle, 6 wake-ups a second (D-0070, D-0071) | 2026-12-17 |
| M54 | Release 0.1.3-preview, performance first | 2026-12-17 |
| M55 | Custom themes: 373 bundled base16 schemes and user files, live-preview picker, welcome step, Create a theme guide | 2026-12-18 |
| M56 | Instant theme picker | 2026-12-18 |
| M57 | Release 0.1.4-preview, 375 themes | 2026-12-18 |
| M61 | Ultra performance campaign: start 61 -> 37 ms, big notes, first index, calendar, Garden, drawings, PDF, web bundle -45%, budgets and `scripts/budget.sh` | 2026-12-20 |
| M62 | Release 0.1.5-preview, the performance campaign | 2026-12-20 |
| M63 | Calendar polish (end dates, date jump, span bars, measured cells, theme-safe fills), the menu strip that stays out, Release 0.1.6-preview | 2026-12-20 |

Finished plans and spikes are in [archive/](archive/).
