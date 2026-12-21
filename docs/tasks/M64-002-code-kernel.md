---
id: M64-002
title: Code blocks that run, part 2: the Python kernel
phase: M64
status: todo
depends_on: [M64-001]
branch: ""
---

## Goal

`app-runtime` can start a Python kernel for one note, run blocks in it with shared variables, stream
the output, stop a runaway block and shut down cleanly, with no cost at all when it is never used.
No UI yet.

## Context

[D-0075](../decisions/0075-run-code-blocks-behind-vault-trust.md) items 3, 5 and 6; M64-001 (the
`Trusted` token); D-0058 (no process on the web build); D-0071 (GPUI's worker threads are capped at
four, so the kernel never uses them); `app-sync/src/oauth.rs` is the only existing `Command` use.

## Scope

In:

- `app_runtime::run`, desktop only (`cfg(not(target_arch = "wasm32"))`):
  - `Kernel::start(trusted: Trusted, note_dir, interpreter)`, `run(code) -> run id`, `stop()`,
    `restart()`, `shutdown()`, `Drop` kills the group.
  - The embedded driver (`include_str!`, about 60 lines of Python): framed JSON lines on stdin and
    stdout (length-prefixed, so output containing newlines or the frame text cannot forge a
    frame), `exec` into one globals dict, stdout and stderr captured into frames with the run id,
    the exception traceback with the driver's own frames removed, `plt.show` is left to M64-005.
  - Command: `-u -X utf8`, process group of its own (`CommandExt::process_group`), working
    directory the note's folder, `PYTHONDONTWRITEBYTECODE=1`, `PYTHONUNBUFFERED=1`; the driver
    exits on stdin EOF.
  - Exactly one reader thread per live kernel, joined on shutdown; the UI side receives events
    through a **bounded** channel, so a block that prints without end blocks on its own pipe
    instead of growing ksic's memory. Output is capped at 1 MiB per run with a final "cut" line.
  - Stop: SIGINT to the group through a direct, exact-pinned `rustix` dependency (`process`
    feature, Unix); if the run has not returned after a short grace, kill the group and report
    that the kernel restarted and its variables are gone.
  - Limits: two live kernels in the app, idle reap after 10 minutes (a deadline checked on the
    next UI event or by the reader's blocking read with a timeout, never a polling timer).
  - Errors are one sentence: interpreter not found, driver failed to start, kernel exited.
- Tests (skip with a printed reason when `python3` is missing): shared state across two runs, a
  syntax error and an exception, a 10 MB print flood is cut at 1 MiB, Stop on `while True: pass`,
  the kernel exits when the handle is dropped (no orphan), the working directory and the absence
  of `__pycache__`, and proptest on the frame codec (round trip, truncated and hostile input).

Out: UI, persistence, figures and tables, other languages, a sandbox, Windows signals.

## Acceptance criteria

- [ ] All the tests above pass with `python3` present and skip cleanly without it.
- [ ] No kernel code runs, and no thread or timer exists, until the first `Kernel::start`
      (a test asserts the module holds no static state); start, idle `RssAnon`, CPU and wake-ups
      re-measured and unchanged.
- [ ] Measured and recorded in the Log (host, versions, median of 5): kernel start to first
      response, `run` to first output byte for `print(1)` on a warm kernel (ksic's own overhead),
      and ksic's `RssAnon` with a live kernel, with the Python process's own RSS listed apart.
- [ ] A flood test shows ksic's memory bounded by the cap while a block prints without end.
- [ ] `./scripts/check.sh` passes (including `cargo deny` with the new direct dependency).

## Verification

```
nix develop -c cargo test -p app-runtime run::
nix develop -c scripts/budget.sh perf 5
nix develop -c ./scripts/check.sh
```

## Log

## Result
