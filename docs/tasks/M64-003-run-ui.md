---
id: M64-003
title: Code blocks that run, part 3: the Run chip, the trust dialog and the output panel
phase: M64
status: todo
depends_on: [M64-002]
branch: ""
---

## Goal

In a note, a `python` block has a **Run** chip; the first Run in an untrusted vault asks for trust;
the output appears in a docked panel with loading, empty and error states. A user who never clicks
Run sees and pays nothing.

## Context

[D-0075](../decisions/0075-run-code-blocks-behind-vault-trust.md); M64-001 and M64-002;
`vendor/zorite-editor/src/lib.rs` (the code card's lang tag and `Copy` chip, `EditorEvent`,
`set_code_languages`) and `vendor/zorite-editor/PATCH.md`; `docs/DESIGN.md` (dialogs, docked
panels, state table, motion); `app-ui/src/shell/dialogs.rs`, `Shell::panel_surface`.

## Scope

In:

- **Editor patch** (recorded in `PATCH.md`): a `Run` chip beside `Copy` on a fenced block whose
  language the host marks runnable (`set_runnable_languages`, empty by default, so every other
  host and block is untouched), and `EditorEvent::RunCode { range, lang, source }`. The chip's
  hit area joins the chrome bounds the editor already stores; no new per-row vector and no change
  to rows that are not code cards.
- **Entry points:** the chip, `ctrl-enter` with the caret in a block (check the keymap for
  conflicts first), palette commands `Run code block`, `Stop`, `Restart kernel` and
  `Revoke code trust for this vault`. Every one is reachable by keyboard.
- **Trust dialog** through `dialogs.rs`: the title names the vault, the body the consequence
  (D-0075 item 1), footer `Cancel` and `Trust and run` (primary), Enter commits, Escape cancels,
  focus returns to the note. A failed write of the trust file is one sentence with `Role::Alert`
  above the footer. Declining runs nothing and keeps the chip.
- **Output panel**, docked flush with hairlines on open sides, selectable text, `Loading` while the
  kernel starts, an empty state with the hint `Run a block to see its output.`, a danger error
  with `Retry`, a muted `Output cut at 1 MiB.` line, and Stop shown while a block runs. Output
  reaches the UI thread in at most one update per frame; the view appends, never re-lays-out the
  whole text.
- **Not runnable here:** in the Flatpak, on a missing interpreter, or when the kernel limit is hit,
  the chip stays and a click shows one sentence saying why. The web build never shows the chip.
- Kernels are shut down when the note's tab closes, the vault changes, the window closes and the
  app quits; a torn-off note takes its kernel with it.
- `docs/DESIGN.md` gets the new anatomy (chip, panel, trust dialog); README gets one limit line
  ("code runs with your permissions, unsandboxed; Python only").
- Tests: `#[gpui_kit::test]` view models for the trust flow (untrusted shows the dialog, trusted
  runs, declined runs nothing, revoke asks again), the panel states, and tab close killing the
  kernel. Xephyr evidence of the chip, the dialog, a result and an error (`scripts/ui.sh`).

Out: inline output under the block (M64-006), figures and tables (M64-005), other languages,
saved outputs.

## Acceptance criteria

- [ ] In an untrusted vault nothing runs until `Trust and run` is chosen; after it, `revoke` asks again.
- [ ] Two blocks in a note share variables; Stop interrupts `while True: pass`; closing the tab
      leaves no Python process.
- [ ] A note with no Run click never starts a thread, process or timer (a test and a process-list check).
- [ ] The editor patch adds nothing to the large-note path: the 1 MB-note open and keystroke
      numbers (M61-009's scenario) are unchanged beyond noise.
- [ ] Reduced motion and the tokens rules hold; no new animation.
- [ ] `./scripts/check.sh` passes.

## Verification

```
nix develop -c cargo test --workspace
scripts/ui.sh up && scripts/ui.sh key ctrl+Return && scripts/ui.sh shot run.png
nix develop -c scripts/budget.sh perf 5
```

## Log

## Result
