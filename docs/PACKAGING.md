# Packaging and distribution

Where ksic ships and how to submit it. One identity everywhere: app id
`io.github.quesadx.ksic`, desktop file `io.github.quesadx.ksic.desktop`, metainfo
`io.github.quesadx.ksic.metainfo.xml`, icon `io.github.quesadx.ksic.svg`, binary `ksic`.
The release tarball holds everything a build needs (the four `vendor/` patches are
committed), so no channel needs a source overlay.

| Channel | File in this repo | State |
|---|---|---|
| GitHub release `.flatpak` bundle | `packaging/flatpak/io.github.quesadx.ksic.yml` | live, built by `release.yml` on a `v*` tag |
| AUR | `packaging/aur/PKGBUILD` | ready, submit to `aur.archlinux.org` |
| nixpkgs | `packaging/nixpkgs/package.nix` | ready, open a PR to `NixOS/nixpkgs` |
| Flathub | none on purpose (see below) | write the manifest yourself, then submit |

macOS and Windows are not packaged: there is no build yet (M60-001, M60-002), so no
Homebrew cask and no `.exe`.

## Flathub's AI policy, and why there is no manifest here

Flathub's requirements (https://docs.flathub.org/docs/for-app-authors/requirements#generative-ai-policy)
say:

- a Flathub manifest must not contain AI-generated or AI-assisted content, and
  disclosure does not exempt it;
- AI tools or agents must not open or automate submission pull requests, or write their
  commit messages, descriptions, review comments or replies;
- AI-generated material elsewhere in the app or its packaging must be disclosed in the
  submission, with the parts and extent.

So the Flathub manifest (`io.github.quesadx.ksic.yml` in the PR) must be written by you,
and the PR must be opened and written by you. This repo ships no Flathub manifest draft
for that reason; the checklist below is what the file needs. The app's
`resources/io.github.quesadx.ksic.metainfo.xml` and the desktop-file edits were
AI-assisted: either rewrite them in your own words before submitting, or disclose them
in the PR as the policy asks.

## Flathub: step by step

### 0. One-time setup

```sh
flatpak install -y flathub org.flatpak.Builder
flatpak remote-add --if-not-exists --user flathub https://dl.flathub.org/repo/flathub.flatpakrepo
```

Runtime `org.freedesktop.Platform`/`Sdk` `25.08` is what the manifest targets (the latest
at the time of writing; Flathub requires the latest branch). The toolchain comes from
`org.freedesktop.Sdk.Extension.rust-stable`, which is at **1.100.1**, the version
`rust-toolchain.toml` pins — no toolchain module is needed.

### 1. Write the manifest

Make a scratch directory with `io.github.quesadx.ksic.yml` in it. The style guide
(https://docs.flathub.org/docs/for-app-authors/requirements#flatpak-builder-manifest-style-guide)
fixes the key order and the 2-space YAML. It must contain:

- Top level: `app-id`, `runtime` (`org.freedesktop.Platform`), `runtime-version`
  (`"25.08"`), `sdk` (`org.freedesktop.Sdk`), `sdk-extensions` with
  `org.freedesktop.Sdk.Extension.rust-stable`, `command: ksic`, `finish-args`, `modules`.
- `finish-args`, each one justified in the PR body:

  | Argument | Why |
  |---|---|
  | `--socket=wayland`, `--socket=fallback-x11` | the two display servers GPUI supports |
  | `--device=dri` | Vulkan render node (Vulkan-first, D-0050) |
  | `--share=ipc` | X11 shared memory |
  | `--share=network` | WebDAV sync is live (D-0058) |
  | `--filesystem=home` | vaults live anywhere and `settings.json` stores the path; the document portal would hand back `/run/user/<uid>/doc/...` paths that must not be persisted |
  | `--talk-name=org.freedesktop.secrets` | keyring (D-0032) |

- One module, `name: ksic`, `buildsystem: simple`:
  - `build-options`: `append-path: /usr/lib/sdk/rust-stable/bin`, and
    `env: CARGO_HOME: /run/build/ksic/cargo` (the generated cargo config lives there).
  - `build-commands`: `cargo build --release --locked --offline --package app-ui`; install
    `target/release/app-ui` as `/app/bin/ksic.bin` plus a two-line `/app/bin/ksic`
    wrapper that exports `MALLOC_ARENA_MAX=1` and execs `ksic.bin "$@"` (D-0056); install
    `resources/ksic.desktop`, the SVG and the metainfo under the app-id names shown at
    the top of this file. `LICENSE` sits in the source root, so flatpak-builder installs
    it under `share/licenses/$FLATPAK_ID` on its own.
  - `sources`: the tag archive
    `https://github.com/quesadx/ksic-notes/archive/refs/tags/v0.1.6-preview.tar.gz` with
    its `sha256` (hex, see "On every release"), then `- cargo-sources.json`. Do not add
    `--share=network` to `build-args`: builds have no network. `x-checker-data` is
    optional; if you add it, use `type: git` with a `tag-pattern` matching the tag and a
    `url-template` for the archive.

### 2. Generate `cargo-sources.json`

Next to the manifest, in the same directory (it is generated, ~4 MB, and belongs only in
the Flathub PR — never commit it here):

```sh
curl -fsSLO https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/master/cargo/flatpak-cargo-generator.py
uv run flatpak-cargo-generator.py Cargo.lock -o cargo-sources.json
# without uv:
# nix shell nixpkgs#python3Packages.aiohttp nixpkgs#python3Packages.tomlkit \
#   -c python3 flatpak-cargo-generator.py Cargo.lock -o cargo-sources.json
```

### 3. Build and run

```sh
flatpak run --command=flathub-build org.flatpak.Builder --install io.github.quesadx.ksic.yml
flatpak run io.github.quesadx.ksic ~/notes
```

Check, inside the sandbox: the setup window and a vault open on Wayland and under
`DISPLAY` (X11); logs say Vulkan, not the GL fallback; a note edits and saves; the vault
picker works and the chosen path persists in `settings.json`; `ksic secret` round-trips
through the keyring; config lives under `~/.var/app/io.github.quesadx.ksic/` (expected —
do not widen permissions to share the host config).

### 4. Lint

```sh
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest io.github.quesadx.ksic.yml
flatpak run --command=flatpak-builder-lint org.flatpak.Builder repo repo
appstreamcli validate --no-net resources/io.github.quesadx.ksic.metainfo.xml
```

Common failures and their cause: an `app-id` that differs from the metainfo `<id>` or the
desktop filename; the metainfo not installed; a `finish-args` entry without a reason in
the PR; a missing `cargo-sources.json` entry; a source with no `sha256`; a key out of the
style guide's order. If the aarch64 build fails and the app is x86_64-only, add a
`flathub.json` at the top level (`{"only-arches": ["x86_64"]}`).

### 5. Submit

Follow https://docs.flathub.org/docs/for-app-authors/submission:

1. Fork `flathub/flathub` with "Copy the master branch only" **unchecked**.
2. `git clone --branch=new-pr https://github.com/quesadx/flathub.git && cd flathub`
3. `git checkout -b io.github.quesadx.ksic new-pr`
4. Copy `io.github.quesadx.ksic.yml` and `cargo-sources.json` to the **top level** of the
   repo, `git add` both, commit, push.
5. Open the PR against the **`new-pr`** base branch, title `Add io.github.quesadx.ksic`.
   In the body: what ksic is, the permission table above, and the AI disclosure from the
   policy note. Do not remove the PR template.
6. Answer review comments in the same PR (do not close and reopen it, and do not merge
   `master` into the branch). When comments are resolved, comment `bot, build`.
7. On approval, accept the write-access invitation to the new
   `flathub/io.github.quesadx.ksic` repository within a week; GitHub 2FA must be on.

### 6. After acceptance

Releases become PRs to `flathub/io.github.quesadx.ksic`: bump the archive URL and
`sha256`, regenerate `cargo-sources.json` from the new `Cargo.lock`, and update the
metainfo's `<releases>` entry in the ksic repo (the metainfo ships inside the app).

## nixpkgs: step by step

1. The file is `pkgs/by-name/ks/ksic/package.nix` — copy `packaging/nixpkgs/package.nix`.
2. Add yourself to `maintainers/maintainer-list.nix` (handle `quesadx`, your name,
   `githubId`) and set `meta.maintainers = [ lib.maintainers.quesadx ];` in the package.
   Reviewers will ask for this.
3. The package builds with `rustPackages_1_100`; if that attribute is gone from
   nixpkgs-unstable by then, use the versioned rust package that is there. `doCheck =
   false` is deliberate: `scripts/check.sh` is the test gate and a Nix check would build
   every test target against a second profile.
4. Build it locally:

   ```sh
   nix build --impure --no-link --expr 'let pkgs = import (builtins.getFlake "github:NixOS/nixpkgs/nixos-unstable") {}; in pkgs.callPackage ./packaging/nixpkgs/package.nix {}'
   ```

   The first run with `lib.fakeHash` prints the real `hash`, the second the `cargoHash`;
   both are already filled in for 0.1.6-preview.
5. Fork `NixOS/nixpkgs`, branch `ksic-init`, commit
   `ksic: init at 0.1.6-preview`, push, open the PR. Wait for review; `nixpkgs-review pr
   <number>` is what reviewers run.
6. After it lands, bumps are `nix-update ksic` in a nixpkgs checkout (it updates
   `version`, `hash` and `cargoHash` from the GitHub tag).

## AUR: step by step

```sh
cd packaging/aur
makepkg -si                              # build and install locally first
makepkg --printsrcinfo > .SRCINFO
```

Create the `ksic` package on `aur.archlinux.org` (SSH key in your account), clone it,
copy `PKGBUILD` and `.SRCINFO`, commit, push. `depends` mirrors the binary's `ldd` and
the libraries GPUI dlopens; `makedepends` is `cargo`, `cmake`, `pkgconf`, `wayland`.

## On every release

Bump three places and the metainfo:

- `resources/io.github.quesadx.ksic.metainfo.xml`: `<releases>` entry.
- `packaging/flatpak/io.github.quesadx.ksic.yml`: url and `sha256`.
- `packaging/nixpkgs/package.nix`: `version`, then `nix build` once with `lib.fakeHash`
  for the new `hash` and `cargoHash`.
- `packaging/aur/PKGBUILD`: `pkgver` and `sha256sums`.

The tarball is
`https://github.com/quesadx/ksic-notes/archive/refs/tags/v<version>.tar.gz`:

```sh
curl -fsSL -o ksic.tar.gz https://github.com/quesadx/ksic-notes/archive/refs/tags/v0.1.6-preview.tar.gz
sha256sum ksic.tar.gz   # hex for PKGBUILD and Flathub; the Nix hash is the unpacked tree
```

For the Nix hash, `nix-prefetch-url --unpack <url>` then `nix hash to-sri --type sha256
<base32>`.
