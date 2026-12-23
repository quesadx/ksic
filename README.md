<p align="center">
  <img src="resources/branding/ksic/app/vector/ksic_app.svg" alt="ksic icon" width="96">
</p>

<h1 align="center">ksic</h1>

<p align="center">
  An ultra lightweight desktop workspace for Markdown notes, a plain .ics calendar,<br>
  SVG drawings and the Garden. Native Rust on <a href="https://www.gpui.rs">GPUI</a>.
  No web view, no account, no telemetry.
</p>

<p align="center">
  <a href="https://github.com/quesadx/ksic-notes/releases/latest"><img src="docs/download-flatpak.svg" alt="Download the ksic Flatpak" width="210"></a>
  <a href="#with-nix"><img src="docs/run-nix.svg" alt="Run ksic with Nix" width="210"></a>
  <img src="docs/windows-macos-soon.svg" alt="Windows and macOS builds: coming soon" width="210">
  <a href="https://ksic.qsdx-cloud.dev/"><img src="docs/on-the-web.svg" alt="Try the ksic web demo" width="210"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#performance">Performance</a> ·
  <a href="#features">Features</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#configuration">Configuration</a> ·
  <a href="#development">Development</a>
</p>

<p align="center">
  <img src="docs/screenshots/home.png" alt="ksic home: today's events and recent notes beside the note tree" width="900">
</p>

> [!WARNING]
> **Raw preview.** ksic is early and rough. It is careful with your files (atomic writes,
> deletes go to `.trash/`, read-only files are left alone), but back up your vault and
> expect bugs. Please [report what breaks](../../issues/new/choose). Built with the help
> of AI coding tools.

## Why ksic

- **Ultra light, ultra fast.** First frame **37 ms** after launch, about **9 MB** of private memory
  at idle, under 0.1% CPU. Drawn on the GPU by GPUI: no Electron, no browser engine.
- **Files first.** Notes are `.md`, events are `.ics`, drawings are `.svg`. The SQLite
  index is disposable, so your vault is never locked in.
- **Private.** No account, no telemetry. Your notes stay on your machine.
- **Yours.** 375 themes (two of ksic's own, 373 base16), previewed live, and every key
  binding can be changed.

## Install

Linux only. The Flatpak works on any distro and needs no Nix.

Grab `ksic-preview-<version>-x86_64.flatpak` from the
[latest release](https://github.com/quesadx/ksic-notes/releases/latest), then:

```sh
flatpak install --user ./ksic-preview-<version>-x86_64.flatpak
flatpak run io.github.quesadx.ksic
```

### With Nix

Needs [Nix](https://nixos.org/download) with flakes. Pick the row for your system:

| You are on | Use |
|---|---|
| NixOS | `nix run github:quesadx/ksic-notes` |
| Other distro (AMD or Intel GPU) | `nix run github:quesadx/ksic-notes#gl` |
| Other distro (NVIDIA driver) | `nix run --impure github:nix-community/nixGL -- nix run github:quesadx/ksic-notes` |

Nix builds ksic from source, but the flake points at a `ksic` Cachix cache that serves a
prebuilt binary. Answer `y` when Nix offers to trust it (or add `--accept-flake-config`);
without the cache the first run compiles for about 15 minutes. To install instead of trying it, run
`nix profile add github:quesadx/ksic-notes#gl` (drop `#gl` on NixOS), then `ksic`.
On first start ksic asks for a vault folder and remembers it.

Off NixOS, Nix cannot see your system GPU driver and ksic fails with
`Failed to create surface`; `#gl` runs it on Nix's own Mesa. The proprietary NVIDIA driver
needs [nixGL](https://github.com/nix-community/nixGL), as in the table.

### From a clone

```sh
./scripts/install.sh            # build and install to ~/.local/bin, with a desktop entry
./scripts/install.sh update     # rebuild and overwrite
./scripts/install.sh uninstall  # remove
```

macOS and Windows are untested.

## Performance

Speed and memory come first. Measured on the release build by
[`scripts/perf.sh`](scripts/perf.sh) (idle, 5-note vault, fat-LTO, headless Wayland on an
AMD GPU with Vulkan, warm shader cache, median of 5):

| | First build measured | Now |
|---|---:|---:|
| Launch to first frame | 137 ms | **37 ms** |
| Private memory (`RssAnon`) | 16.8 MB | **9.3 MB** |
| CPU to start (first 6 s) | 190-240 ms | **50 ms** |
| CPU at idle | under 0.2% | **under 0.1%**, 6 wake-ups a second |

Big notes stay quick (release, steady frame and one typed character): a 20 KB note repaints in
0.6 ms and takes 1.0 ms per keystroke, 200 KB in 0.7 / 4.3 ms, 1 MB in 0.8 / 20 ms. The Garden lays out
5,000 notes in 6 ms, off the UI thread. A cold shader cache makes the first launch slower (about 120 ms).
Other GPUs and operating systems are not measured yet.

Most of it was deleting work: one GPU instance, shaders compiled at build time, a
fixed-address binary, no font scan at start, four background threads at most, nothing
polling. Each step, with its measurement, is in [PERFORMANCE.md](docs/PERFORMANCE.md),
[RAM.md](docs/RAM.md) and the [decision records](docs/decisions/README.md).
To reproduce the table: `cargo build --release -p app-ui && scripts/perf.sh` (needs `sway`).

## Features

| | |
|---|---|
| **Notes** | Live and Source editors, reading view (`f5`), `[[wikilinks]]` with backlinks and link-rewriting renames, full-text search, daily notes, tabs |
| **Math** | LaTeX typeset live, inline (`$A = LU$`) and as blocks (`$$…$$`). Click a formula to edit it visually, with a symbol palette; the plain LaTeX stays visible |
| **Calendar** | Plain `.ics` files: month and week grids, repeats, reminders, time zones, import and export. An event can link to its note |
| **Drawings** | Shapes, attached arrows, pen, text, layers, undo. A drawing is an ordinary `.svg` any viewer opens and ksic reopens for editing; PNG and SVG export |
| **PDF viewer** | Native read-only tab with lazy page rendering off the UI thread |
| **Garden** | Your vault as isometric beds of roses, lilies and sunflowers, one per note, graded by time of day |

Try it in the [example vault](examples/vault): open `Drawings/Showcase.svg` and change anything.

| Key | Action |
|---|---|
| `ctrl-p` | Jump to a note |
| `ctrl-shift-p` | Command palette |
| `ctrl-shift-c` | Calendar |
| `ctrl-alt-d` | Daily note |
| `f5` | Reading view |

## Screenshots

<table>
  <tr>
    <td><img src="docs/screenshots/math.png" alt="A formula sheet with typeset math"><br><sub>Math, typeset live in a note</sub></td>
    <td><img src="docs/screenshots/calendar.png" alt="Month calendar"><br><sub>Calendar, month view with the day list</sub></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/drawing.png" alt="Drawing with the pen panel"><br><sub>Drawings, pen panel</sub></td>
    <td><img src="docs/screenshots/garden.png" alt="The Garden"><br><sub>Garden</sub></td>
  </tr>
</table>

## Known limits

- Remote sync (WebDAV, Google Drive, CalDAV) is off in this build
  ([D-0034](docs/decisions/0034-remote-sync-dormant.md)).
- Linux only: no updater, AppImage or installers, and no HTML, PDF or DOCX export.
- Calendar: no editing of a single occurrence of a repeating event; new events use floating
  local time.
- Notes must be UTF-8; other encodings open read-only.
- PDFs are view-only: no text selection or search, no encrypted PDFs.
- No screen-reader text in the note editor, no editor splits, graph view, plugins or mobile app.

## Configuration

ksic reads optional `settings.json` and `keymap.json` from `<vault>/.ksic/`, falling back
to `$XDG_CONFIG_HOME/ksic` (or `$KSIC_CONFIG_DIR`). Both allow comments and trailing
commas. Broken files fall back to defaults and show a warning; ksic never rewrites a file
it cannot parse.

```jsonc
// settings.json
{
  "vault": "~/notes",
  "theme": "light",               // or a scheme id such as "nord" (View > Theme…)
  "daily_folder": "Daily",        // daily notes: Daily/YYYY-MM-DD.md
  "editor_font_size": 14,         // px (8-32)
  "garden_time": "auto",          // auto, dawn, day, golden, dusk, night or "18:30"
}

// keymap.json
{
  "palette::OpenNotes": ["ctrl-p", "ctrl-o"],
  "note::ToggleSource": "ctrl-shift-m",
  "calendar::ToggleCalendar": "ctrl-shift-c",
}
```

A keymap entry replaces the default for that action; an empty array disables it. Zoom the
UI with `ctrl-=`, `ctrl--` and `ctrl-0`; editor text size has its own `ctrl-shift-=` and
`ctrl-shift--`. Syntax and limits: [D-0013](docs/decisions/0013-settings-keymap.md).

## Development

The dev shell is pinned with Nix and provides Rust, cargo-nextest, cargo-deny and the
native libraries GPUI needs:

```sh
nix develop -c ./scripts/check.sh   # the quality gate
nix develop -c cargo run -p app-ui  # run the app
```

[AGENTS.md](AGENTS.md) has the rules and workflow, [docs/PLAN.md](docs/PLAN.md) what is
next, [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) the crates and files on disk, and
[docs/decisions/](docs/decisions/README.md) why things are the way they are. A browser
build (WebAssembly, `run-web`) is work in progress.

Pull requests, issues and ideas are welcome; for anything big, open an issue first.

## Licence

MIT, see [LICENSE](LICENSE). If you build on ksic, a mention and a link back is
appreciated. The bundled colour themes are the base16 schemes of
[tinted-theming/schemes](https://github.com/tinted-theming/schemes) (MIT); credits in
[app-ui/assets/themes/CREDITS.md](app-ui/assets/themes/CREDITS.md).
