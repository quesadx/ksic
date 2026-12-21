# Packaging

Three channels, one identity: app id `io.github.quesadx.ksic`, desktop file and
metainfo of the same name, binary `ksic`. The release tarball already holds
everything a build needs (the four `vendor/` patches are committed), so no channel
needs a source overlay.

| Channel | File | Who submits | State |
|---|---|---|---|
| GitHub release `.flatpak` bundle | `flatpak/io.github.quesadx.ksic.yml` | `.github/workflows/release.yml` on a `v*` tag | live since 0.1.0 |
| AUR | `aur/PKGBUILD` | the user (`aur.archlinux.org`) | ready |
| nixpkgs | `nixpkgs/package.nix` | a PR to `NixOS/nixpkgs` | ready |
| Flathub | `flatpak/io.github.quesadx.ksic.flathub.yml` | a PR to `github.com/flathub/io.github.quesadx.ksic` | ready, needs `cargo-sources.json` |

macOS and Windows are not packaged: there is no macOS or Windows build yet
(M60-001, M60-002), so no Homebrew cask and no `.exe`.

## On every release

Bump in three places: `flatpak/*.yml` (url, sha256), `nixpkgs/package.nix`
(`version`, then `nix build` for the new `hash`/`cargoHash`), `aur/PKGBUILD`
(`pkgver`, `sha256sums`). `sha256sums` is hex, the Flatpak `sha256` is the same
digest, and the tarball is
`https://github.com/quesadx/ksic-notes/archive/refs/tags/v<version>.tar.gz`:

```sh
curl -fsSL -o ksic.tar.gz https://github.com/quesadx/ksic-notes/archive/refs/tags/v0.1.6-preview.tar.gz
sha256sum ksic.tar.gz
```

## AUR

```sh
cd packaging/aur && makepkg --printsrcinfo > .SRCINFO   # commit both to the AUR repo
makepkg -si                                             # build and install locally first
```

## nixpkgs

```sh
nix build --impure --no-link --expr 'let pkgs = import (builtins.getFlake "github:NixOS/nixpkgs/nixos-unstable") {}; in pkgs.callPackage ./packaging/nixpkgs/package.nix {}'
```

The first run fails on `lib.fakeHash` and prints the real `hash`; the second fails on
`cargoHash` and prints that. Then the PR: the file goes to
`pkgs/by-name/ks/ksic/package.nix`, plus a `quesadx` entry in
`maintainers/maintainer-list.nix` (and `meta.maintainers`). Expect weeks of review;
`nixpkgs-review pr <n>` rebuilds it on their side.

## Flathub

Needs the offline sources in the Flathub repo, generated from `Cargo.lock` and never
committed here (about 4 MB, derived):

```sh
curl -fsSLO https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/master/cargo/flatpak-cargo-generator.py
uv run flatpak-cargo-generator.py Cargo.lock -o cargo-sources.json
# or: nix shell nixpkgs#python3Packages.aiohttp nixpkgs#python3Packages.tomlkit \
#       -c python3 flatpak-cargo-generator.py Cargo.lock -o cargo-sources.json
```

Then submit: fork `flathub/flathub`, branch `io.github.quesadx.ksic`, add the manifest
and `cargo-sources.json`, open the PR with the app id in the title, and answer the
review. `flatpak-builder-lint manifest` and `appstreamcli validate
resources/io.github.quesadx.ksic.metainfo.xml` are the two checks they run.

Two things a reviewer will ask about, already decided here: `--filesystem=home` (the
vault path is stored in `settings.json`, so the document portal's
`/run/user/<uid>/doc/...` paths cannot be persisted) and the `rust-stable` SDK
extension, which is at 1.100.1, the toolchain `rust-toolchain.toml` pins.
