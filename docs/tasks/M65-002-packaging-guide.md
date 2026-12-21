---
id: M65-002
title: Packaging guide, and drop the Flathub manifest draft
phase: M65
status: done
depends_on: []
branch: task/M65-002-packaging-guide
---

## Goal

One step-by-step guide for submitting ksic to Flathub and nixpkgs (and the AUR), written
for the maintainer to follow by hand, and a repo with no AI-written Flathub manifest
draft in it.

## Context

Flathub's requirements forbid AI-generated manifest content and AI-opened submission PRs
(https://docs.flathub.org/docs/for-app-authors/requirements#generative-ai-policy).
`packaging/flatpak/io.github.quesadx.ksic.flathub.yml` from M65-001 is therefore
unusable as a submission and is removed; `docs/PACKAGING.md` replaces
`packaging/README.md` and says what the manifest must contain and why.

## Scope

In: `docs/PACKAGING.md`, remove the Flathub manifest draft, point the bundle manifest
comment at the guide, this task file.

Out: writing the Flathub manifest or opening any PR (the user does both).

## Acceptance criteria

- [x] `docs/PACKAGING.md` covers Flathub (setup, manifest checklist, sources, build,
      lint, submission PR, post-acceptance), nixpkgs (file, maintainer, build, PR,
      updates), AUR and the release bump list.
- [x] `packaging/flatpak/` holds only the release bundle manifest.
- [x] `./scripts/status.sh` and `nix develop -c ./scripts/check.sh` pass.

## Log

- 2026-12-21 agent: started; branch created. Read Flathub requirements and submission
  docs (AI policy, style guide, required files, submission flow, permissions).
  Removed `packaging/flatpak/io.github.quesadx.ksic.flathub.yml`, moved
  `packaging/README.md` to `docs/PACKAGING.md` and rewrote it as the guide.

## Result

`docs/PACKAGING.md` is the step-by-step guide: Flathub (setup, what the manifest must
contain and why, `cargo-sources.json`, build/run checks, lint, submission PR, bumps),
nixpkgs (by-name path, maintainer entry, local build, PR, `nix-update`), AUR, and the
per-release bump list. `packaging/README.md` is folded into it.

Removed `packaging/flatpak/io.github.quesadx.ksic.flathub.yml`: Flathub's policy bans
AI-generated manifest content and AI-opened PRs, so the maintainer writes that file from
the checklist. The release bundle manifest stays. `check.sh` passes.
