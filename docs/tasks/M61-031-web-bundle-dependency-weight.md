---
id: M61-031
title: The web bundle's dependency weight: 6.8 MB of rodata and 31 MB of code that are not ours
phase: M61
status: todo
depends_on: [M61-011]
branch: ""
---

## Goal

Take the web wasm below 20 MB raw (6 MB brotli) by cutting what the browser build does not use, or say why it cannot.

## Context

[M61-011](M61-011-web-and-gate.md) part 1 (PERFORMANCE.md Run 29): 45.0 -> 24.9 MB with the name section off and opt-level `z`.
What is left at opt-level 3 (twiggy, by crate): `.rodata` 7.85 MB of which our assets are about 1 MB, so about 6.8 MB is
dependency tables (syntect grammars through `gpui-kit`'s `syntect` feature, Unicode and font data); code is 31 MB: gpui 3.9,
core 3.0, `app_ui` 2.5, gpui_base 1.9, gpui_component 1.3, naga 1.05, read_fonts 0.73, harfrust 0.66, wgpu_core 0.64, skrifa 0.56,
zorite_editor 0.49, hayro_syntax 0.49, regex_automata 0.46, zune_jpeg 0.46 MB.

## Scope

In: with twiggy on the `z` bundle, price each candidate in bytes before touching anything: the syntect grammars the editor
does not use in the browser; `hayro` (the PDF viewer) and `zune_jpeg` if the web demo has no PDF tab; `naga` and `wgpu_core`
(only if the WebGPU path does not need them, which it probably does); one font face fewer. Lazy loading: split the PDF and
drawing code into a second wasm module that loads on first use (wasm-bindgen `--split-linked-modules` or a dynamic import).

Out: any change to the pinned `gpui-kit` feature set or a vendored crate without a `proposed` ADR and the user's sign-off; the
desktop build.

## Acceptance criteria

- [ ] Each candidate has a byte price and a decision.
- [ ] Wasm raw and brotli sizes before and after in a PERFORMANCE.md run; `scripts/budget.sh size` budgets lowered to match.
- [ ] `./scripts/check.sh` passes.

## Log

## Result
