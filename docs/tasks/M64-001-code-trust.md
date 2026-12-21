---
id: M64-001
title: Code blocks that run, part 1: the vault trust gate
phase: M64
status: todo
depends_on: []
branch: ""
---

## Goal

A vault must be trusted before ksic runs any code from it, and the runtime makes it impossible
to start a kernel without that proof. Nothing visible changes yet; this is the security base the
rest of M64 stands on, plus the "before" performance numbers.

## Context

[D-0075](../decisions/0075-run-code-blocks-behind-vault-trust.md) (the user signs it off first;
this task does not start until its status is `accepted`). `app-runtime/src/config.rs`
(`Config::load_for`: a vault's `.ksic/settings.json` wins over the user's, so it is hostile input),
`app-runtime/src/paths.rs` (`AppPaths`, `index_path` canonicalises the vault root the same way),
AGENTS.md non-negotiables.

## Scope

In:

- **Baseline first.** Run `scripts/budget.sh perf` and the typing and Garden probes on `main`
  before any change; record host, versions and the median of 5 in the Log. These are the "before"
  for the whole phase.
- `app-runtime::trust`: `TrustStore` over `<config dir>/trusted-vaults.json` (canonical path plus
  `jiff` timestamp, JSONC-free plain JSON, atomic write through `config::write_atomic`, all file
  access through `app_core::fs`). `check(root) -> Option<Trusted>`, `grant(root)`, `revoke(root)`,
  `list()`. A missing, unreadable or malformed file means untrusted, never a crash.
- `Trusted`: a token with a private constructor, so only `TrustStore::check` and `grant` create it.
- Settings guard: `run.python` and every future `run.*` key are read from the config directory
  only; in a vault's `.ksic/settings.json` they are dropped with the existing warning. The
  loader's layering is not otherwise changed.
- Nothing is loaded at start: the store is read the first time a Run is attempted, not at vault
  open.

Out: the kernel (M64-002), any UI (M64-003), a sandbox, per-file or per-block trust.

## Acceptance criteria

- [ ] D-0075 is `accepted`.
- [ ] A hostile fixture vault is ignored: its `.ksic/trusted-vaults.json` grants nothing, and its
      `.ksic/settings.json` with `run.python` set changes neither the interpreter nor trust, and
      produces the warning.
- [ ] Trust survives a restart, is per canonical path (a symlink to a trusted vault resolves to the
      same entry), and `revoke` takes effect on the next check.
- [ ] A malformed or unwritable trust file reads as untrusted; a failed write returns an error
      the UI can show in one sentence.
- [ ] Baseline numbers recorded; start, idle `RssAnon`, CPU and wake-ups unchanged with this code in
      (it adds no thread, timer or start-up read).
- [ ] No `unsafe`, no `std::fs`; `./scripts/check.sh` passes.

## Verification

```
nix develop -c cargo test -p app-runtime
nix develop -c scripts/budget.sh perf 5     # before, on main; after, on the branch
nix develop -c ./scripts/check.sh
```

## Log

## Result
