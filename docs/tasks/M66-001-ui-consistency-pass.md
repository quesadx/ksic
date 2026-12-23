---
id: M66-001
title: Whole-app UI consistency pass
phase: M66
status: done
depends_on: []
branch: task/M66-001-ui-consistency-pass
---

## Goal

Every surface follows `docs/DESIGN.md` more closely: the deviations a full walk of the
running app finds (Home, notes, palette, search, menus, calendar, Garden, drawing, right
panel, dialogs, small window, light theme) are fixed with the smallest change and the shared
helpers, and DESIGN.md says what changed.

## Context

- `docs/DESIGN.md` (whole), `AGENTS.md` "UI design system".
- The user asked (2026-12-23) for a pass across the entire app to maximise consistency, layout
  and looks.

## Scope

In (`app-ui` only):

- Status bar: a drawing, PDF or other file tab showed the word count of the last note tab.
- Copy: `3 matchs` in the search footer; `1 more events` on Home.
- Create a theme dialog: the key column wrapped `base00` onto two lines over the next row;
  the note's accessible name did not match its text.
- Top bar: the Settings cell was 12px wider than its label, so the gap before Help was uneven.
- View menu: the views group lacked Garden and did not follow the rail's order; the theme
  rows sat among the panel toggles. About ksic sat in Settings, not Help.
- Garden Legend bar: 12px `xsmall` buttons where every other docked bar uses the 14px
  `small` ghost buttons.
- Item rows (Home Today, the Calendar Day panel): an all-day title did not line up with the
  timed titles beside their time.
- Tab strip context menu: right-clicking a note tab while a view tab was selected showed
  Save and Reading view disabled (state read from the previous frame).

Out (filed as follow-ups):

- The Live editor's own drawing (vendored `zorite-editor`): rounded table, code-block and
  callout corners and a table indented past the text column. A vendored-crate change needs
  the user's sign-off: M66-002.
- Kit context menus use 26px rows (the kit has 20 or 26, not 24); no change without a kit
  patch.

## Acceptance criteria

- [x] Each finding above is fixed, with a test where behaviour or copy changed.
- [x] DESIGN.md describes the changed anatomy (menus, Legend bar, item-row alignment).
- [x] UI evidence under Xephyr, before and after.
- [x] `./scripts/check.sh` passes; start, idle memory and CPU are not touched (no startup,
      timer, thread or cache change).

## Verification

```
nix develop -c cargo nextest run -p app-ui
nix develop -c ./scripts/check.sh
scripts/ui.sh up / shot (1600x1000 and 800x560, dark and light)
```

## Log

- 2026-12-23 agent: started; walked every surface under Xephyr (1600x1000 and 800x560, dark
  and light) and grepped for token, motion and copy violations (none in code: colours, radii,
  durations and glyphs are clean). Findings listed in Scope.
- 2026-12-23 agent: fixes, each with a test that fails without it where it is behaviour:
  - `status_bar.rs`: the word cell only while a note is in front
    (`a_drawing_in_front_shows_no_word_count_from_the_note_behind_it`).
  - `format::count_label` adds `es` after s/x/z/ch/sh (`3 matches`); Home's tail uses it
    (`1 more event`) (`counts_take_the_plural_their_noun_needs`).
  - `themes.rs`: key column `X10` -> `X12` and no wrap; the note's accessible name is its
    text. Test: every key fits one 24px row (39px high before the fix).
  - `scale::MENU_SETTINGS` 5.5 -> 4.75 rem. Measured label gaps File-View-Settings-Help:
    26/28/39px before, 26/28/27px after.
  - View menu: Home, Notes, Calendar, Garden (new row, checked as the rail lights them;
    Notes now uses `notes_selected`, so a drawing checks it like the rail), the display
    toggles, the panels, the theme, the window (Full screen joins zoom), the editor font.
    About ksic moved from Settings to Help under a separator. Tests: the menu row lists and
    `view_menu_checks_the_showing_pane...` now also opens the Garden from View.
  - Garden Legend bar: `small` ghost buttons and 12px cell insets, as the drawing's zoom
    bar; the welcome miniature's bar follows (14px).
  - `item_row`: `marker_slot` keeps a 40px time column (`scale::TIME_SLOT`) on every row of
    a list with times; Home Today and the Day panel set it
    (`day_panel_titles_start_on_one_line_beside_times`; 32px was too narrow for the test
    font's `09:00`, 36px).
  - `tabs.rs`: the strip's context menu reads Save/Reading view state from the shell when it
    opens (`the_tab_menu_describes_the_tab_it_was_opened_on`: Save was disabled before).
- 2026-12-23 agent: `cargo nextest run -p app-ui`: 580 passed. `nix develop -c
  ./scripts/check.sh`: all checks passed (binary 57.46 MB, budget 58.5). Xephyr after shots
  (1600x1000, dark): Home and Day panel titles aligned, View/Settings/Help menus, the theme
  guide's table on one line per key, the Legend bar at 14px, `3 matches`, a drawing tab's
  status bar reads `149 notes`, the tab menu offers Save on a note right-clicked from the
  Garden. Not re-measured with `scripts/perf.sh`: nothing touches startup, a timer, a thread
  or a cache, and the perf vault has no calendar, so the new time slot never renders on the
  measured first frame.
- 2026-12-23 agent: `graphify update .` (code graph current). The doc pass (`/graphify .
  --update`) was not run: the manifest has no doc stamps, so it would re-extract all 349
  documents and 70 images, a full semantic rebuild out of proportion to this task.

## Result

Done. Eight inconsistencies fixed in `app-ui` with new and extended tests; DESIGN.md
records the View/Help menu order and even cells, the Legend bar's buttons, the status bar's
word cell and `TIME_SLOT` item-row alignment. Code tokens, radii, motion and glyphs were
already clean. Follow-up: [M66-002](M66-002-editor-square-corners.md), the Live editor's
rounded tables, code blocks and callouts (vendored `zorite-editor`; needs a decision record
and the user's sign-off). Kit context menus keep 26px rows (the kit offers 20 or 26).
