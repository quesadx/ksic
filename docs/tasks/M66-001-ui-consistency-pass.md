---
id: M66-001
title: Whole-app UI consistency pass
phase: M66
status: doing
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

- [ ] Each finding above is fixed, with a test where behaviour or copy changed.
- [ ] DESIGN.md describes the changed anatomy (menus, Legend bar, item-row alignment).
- [ ] UI evidence under Xephyr, before and after.
- [ ] `./scripts/check.sh` passes; start, idle memory and CPU are not touched (no startup,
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

## Result
