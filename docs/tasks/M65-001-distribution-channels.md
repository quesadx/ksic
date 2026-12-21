---
id: M65-001
title: Distribution channels — nixpkgs, Flathub and the AUR
phase: M65
status: done
depends_on: []
branch: task/M65-001-distribution-channels
---

## Goal

A release can be installed by someone who does not use the flake: from nixpkgs, from
Flathub, or from the AUR. This task writes the three recipes and one AppStream file;
the submissions themselves need the user's accounts and are not in scope.

## Context

- The GitHub release already ships a `.flatpak` bundle built with network
  (`packaging/flatpak/io.github.quesadx.ksic.yml`, `docs/tasks/M38-001`).
- `flake.nix` already builds the package for NixOS and, via `nixGL`, off it.
- `packaging/README.md` holds the bump and submit commands.
- The app id is `io.github.quesadx.ksic`; the binary is `ksic`; the licence is MIT and
  the repository is public, so all three channels are allowed.
- Flathub's `org.freedesktop.Sdk.Extension.rust-stable` is at 1.100.1, the version
  `rust-toolchain.toml` pins, so no toolchain module is needed.
- macOS and Windows have no build yet (M60-001, M60-002), so no Homebrew cask.

## Scope

In:

- `resources/io.github.quesadx.ksic.metainfo.xml` (AppStream, needed by Flathub).
- One desktop identity: `resources/ksic.desktop` carries `Icon=io.github.quesadx.ksic`
  and the file is installed under the app id everywhere (`flake.nix`,
  `scripts/install.sh`, both Flatpak manifests, the PKGBUILD).
- `packaging/nixpkgs/package.nix`, `packaging/aur/PKGBUILD`,
  `packaging/flatpak/io.github.quesadx.ksic.flathub.yml`, `packaging/README.md`.

Out: opening the PRs, `cargo-sources.json` (4 MB, derived, belongs to the Flathub
repo), aarch64 builds, the portal-path question (`--filesystem=home` is kept), macOS.

## Acceptance criteria

- [x] `appstreamcli validate resources/io.github.quesadx.ksic.metainfo.xml` passes.
- [x] `bash -n packaging/aur/PKGBUILD` passes and `depends` match the binary's `ldd`.
- [x] The nixpkgs expression evaluates and its two hashes are real, not `lib.fakeHash`.
- [x] `nix develop -c ./scripts/check.sh` passes.
- [x] The flake install step produces `bin/ksic`, the app-id desktop file, the icon and
      the metainfo (the full `nix build .#` compiles; its first run stopped at the
      metainfo install only because the new file was still untracked).

## Verification

```
appstreamcli validate resources/io.github.quesadx.ksic.metainfo.xml
bash -n packaging/aur/PKGBUILD
nix build .# --no-link
nix develop -c ./scripts/check.sh
```

## Log

- 2026-12-21 agent: started; branch created. Facts checked: repo public and MIT,
  Flathub rust extension 1.100.1, nixpkgs input has `rustPackages_1_100`, `ldd` of
  `target/release/app-ui` links only libc, xcb and xkbcommon.
- 2026-12-21 agent: one identity everywhere — `resources/ksic.desktop` now carries
  `Icon=io.github.quesadx.ksic` and `StartupWMClass=ksic`, and the flake, `install.sh`,
  both Flatpak manifests and the PKGBUILD install it and the SVG under the app id.
- 2026-12-21 agent: `appstreamcli validate --no-net` on the new metainfo: "Validation
  was successful." `bash -n packaging/aur/PKGBUILD` ok; both manifests parse as YAML.
- 2026-12-21 agent: hashes for `packaging/nixpkgs/package.nix` filled from a fakeHash
  build of the same file against the flake's pinned nixpkgs
  (`f13cc2263db2`): src `sha256-ZO5S/5eGOXVrvkZrr94vjir0ZM73SBpOV6J61sVcG3k=`
  (same as `nix-prefetch-url --unpack`), cargo
  `sha256-w0aUFoVOkBXUJyLaP+Ymp7zL21LJzjTW/oA2TI3V4f8=`. The expression evaluates
  (`drvPath` resolves).
- 2026-12-21 agent: `nix develop -c ./scripts/check.sh` passed (all 978 tests, clippy,
  deny, budgets: desktop 57.47 MB, web 24.92 MB / 7.16 MB).
- 2026-12-21 agent: flake install step checked against the existing release binary:
  the four files land at the app-id paths. The full `nix build .# --no-link` compiled
  in 15 min 08 s and then failed at the metainfo `install` because a path flake only
  copies tracked files and the new metainfo was still untracked; re-run after commit.
- 2026-12-21 agent: submitted nothing — the AUR, nixpkgs and Flathub PRs need the
  user's accounts. `docs/PLAN.md` is not touched here: it carries another session's
  uncommitted M64 work in the working tree.

## Result

Three recipes and one AppStream file, all on the app id `io.github.quesadx.ksic`:

- `packaging/aur/PKGBUILD` — source build from the release tarball, `makepkg
  --printsrcinfo` then upload to the AUR.
- `packaging/nixpkgs/package.nix` — `pkgs/by-name/ks/ksic/package.nix`, real `hash`
  and `cargoHash`, `maintainers` left for the maintainer-list PR.
- `packaging/flatpak/io.github.quesadx.ksic.flathub.yml` — offline build on the
  `rust-stable` SDK extension (1.100.1), `cargo-sources.json` generated outside the
  repo; the existing network bundle manifest stays for GitHub releases.
- `resources/io.github.quesadx.ksic.metainfo.xml`; the desktop file, icon and
  `install.sh` moved to the app-id names (one identity, window grouping included).

Not verified here: a Flathub build (needs the freedesktop runtime and the generated
sources), an actual `makepkg` run, and the nixpkgs PR itself. Follow-up when the PRs
open: the Flathub reviewer's `--filesystem=home` question (answer in
`packaging/README.md`) and aarch64.
