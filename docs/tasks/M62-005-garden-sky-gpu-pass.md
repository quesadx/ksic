---
id: M62-005
title: Garden sky on the GPU: a real raymarch pass
phase: M62
status: todo
depends_on: [M62-004]
branch: ""
---

## Goal

M62-004's sky is raymarched on the CPU (baked off the UI thread, composited by the GPU as quads). A shader pass would
march every frame at screen resolution: clouds that evolve in time, true parallax, god rays radiating from the sun, and
bloom of the whole frame (plant heads, flowers), at a cost of a few draw calls.

## Context

GPUI draws paths, quads, sprites and shadows from one precompiled shader module (D-0069); there is no custom pipeline hook.
A pass needs a **vendored-crate patch** to `vendor/gpui-pre-wgpu` (a new pipeline, a primitive in the scene, the web
shader in `shaders_webgl.wgsl`) and a Vulkan-only SPIR-V build step (`build.rs`). That is a stack change.

## Scope

In: a `proposed` ADR first (what the patch adds, its `PATCH.md` entry, RSS and start-time cost measured with a prototype,
the WebGL path); the user's sign-off; then the pass, the toggle stays the same (View > Garden sky).

Out: anything before the ADR is signed off.

## Acceptance criteria

- [ ] `proposed` ADR with a measured prototype (idle `RssAnon`, start time, frame time on llvmpipe and a real GPU).
- [ ] The user's sign-off recorded.
- [ ] `./scripts/check.sh` passes.

## Log

- 2026-12-20: filed by M62-004.
