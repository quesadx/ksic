# D-0075: Run code blocks, behind a per-vault trust

- Status: proposed (needs the user's sign-off: the first feature that executes user-supplied code)
- Date: 2026-12-20
- Task: M64-001

## Context

The wanted feature is a Jupyter-like loop in a note: a fenced ```` ```python ```` block gets a
**Run** chip, its output shows beside the note, and variables survive from one block to the next.
It is the first thing in ksic that executes code, and a vault is not trusted input: people clone
a folder of `.md` files from the internet, and ksic must never run anything because a vault was
opened.

Facts that shape the decision (checked in the tree on 2026-12-20):

- A vault's `.ksic/settings.json` and `keymap.json` **win over** the user's config files when they
  exist (`app-runtime/src/config.rs`, `Config::load_for`). A vault can therefore set any setting
  it likes, so an interpreter path or a trust flag read from there would be attacker-controlled.
- The Flatpak build cannot see the host's Python, and the web build has no process (D-0058).
- `unsafe` is forbidden in our crates (no `libc::kill`); `rustix 1.1.6` with the `process`
  feature is already in `Cargo.lock` (through GPUI's async stack), so a safe `kill_process_group`
  needs no new crate version.
- The project's first priority is start time, idle RAM and idle CPU (AGENTS.md "Main focus").

## Decision

1. **Nothing runs until the user trusts the vault.** Every vault starts untrusted. There is no
   prompt when a vault opens (a modal for every vault would put a dialog in the first frame and
   nag everyone who never runs code). The first **Run** in an untrusted vault opens a dialog:
   "Trust this vault to run code?" with the consequence ("Code in `<name>` will run on this
   computer with your permissions. ksic does not sandbox it.") and the results `Cancel` and
   `Trust and run`. Declining runs nothing. Alternative considered: ask when the vault opens;
   rejected for the cost above, kept open if the user prefers it.
2. **Trust lives outside the vault.** `<config dir>/trusted-vaults.json` (the same directory as
   `settings.json`, so the user can read and edit it): a list of canonical vault paths with the
   time they were trusted, written atomically. Nothing under `<vault>/.ksic/` can grant, imply or
   widen trust; a hostile vault that ships `.ksic/trusted-vaults.json` changes nothing. A palette
   command, `Revoke code trust for this vault`, removes the entry. Moving a vault asks again
   (the key is the canonical path).
3. **Trust is enforced in the runtime, not only the UI.** `app_runtime::run` exposes a `Trusted`
   token that only `TrustStore::check(root)` can create, and `Kernel::start` requires it, so a UI
   bug cannot skip the gate. The `ksic` CLI and the MCP server (M59-002) never execute code and
   expose no run command.
4. **The interpreter comes from user-level config only.** `run.python` (default `python3`, found on
   `PATH`) is read from the config directory's `settings.json`; a `run.*` key in a vault's
   `.ksic/settings.json` is ignored and shows the existing settings warning. A relative path is
   never resolved against the vault.
5. **One kernel per open note, started on the first Run.** A small embedded Python driver
   (`include_str!`, about 60 lines) reads framed requests on stdin, runs each block with `exec` in
   one globals dict, and returns framed output; no ipykernel, no ZMQ, no extra Python package.
   The kernel runs in its own process group with the note's folder as its working directory,
   `PYTHONDONTWRITEBYTECODE=1` (no `__pycache__` written into the user's vault),
   `PYTHONUNBUFFERED=1` and UTF-8 I/O. It exits when its stdin closes, so a ksic crash leaves no
   orphan. Stop is SIGINT to the group through `rustix` (Unix); if the block does not return
   within a short grace the group is killed and the kernel restarts (state lost, and the panel
   says so). Windows uses kill and restart until M60-001.
6. **Limits.** At most two live kernels in the app; a kernel idle for 10 minutes is shut down; a
   run's output is capped at 1 MiB (a final line says it was cut); no default run timeout (a
   visible Stop is always shown while a block runs).
7. **Output stays out of the Markdown.** The note holds only the code. Output is in memory in the
   MVP and, later, in `.ksic/outputs/` (disposable and gitignored, like `workspace.json`).
8. **Platforms.** Desktop only, behind `cfg(not(target_arch = "wasm32"))`; the web bundle gains
   nothing. In the Flatpak the Run chip shows a one-sentence reason instead of running.
9. **No sandbox in this decision.** The code has the user's permissions, exactly as in Jupyter; the
   dialog and the README say so. A sandbox (Landlock or bubblewrap) is a separate decision.
10. **Performance is a requirement, not a hope** (M64-004): zero cost until the first Run, and a
    budget for every number in "Consequences".

New dependency: `rustix =1.1.6` with `process` as a direct, exact-pinned dependency of
`app-runtime` (Unix only). The lockfile gains no crate and the licence is already allowed.

## Consequences

- Opening a vault, reading it and every non-run feature behave exactly as today; start time, idle
  `RssAnon`, idle CPU and wake-ups are re-measured with the feature present and unused and must
  not move beyond noise (budgets in PERFORMANCE.md, `scripts/budget.sh`).
- When used, ksic's own overhead is what is budgeted: click to first output byte, UI frame time
  while a block floods output, and ksic's memory with a kernel alive. The kernel's memory and
  Python's start-up time are Python's; they are recorded separately and never claimed as ksic's
  speed, and no comparison with other tools is made.
- A user who trusts a vault and then pulls new commits into it runs the new code on the next
  Run; the dialog says trust is per vault, not per file. Revisit with per-block hashes if that
  proves too coarse.
- Harder: a vendor patch to `zorite-editor` (the Run chip and one event; inline output is a
  separate spike, M64-006) and one more dialog to keep in the DESIGN rules.
- Revisit when a sandbox is wanted, when another language needs a real kernel, or if the Flatpak
  gains a way to reach a host interpreter without widening its permissions.
