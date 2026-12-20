# wasm: what it is and why it is leftover

## Why leftover

- No page under `workers/api/public` loads a module built from this crate. The three wasm files the deployed
  apps load are built from `crates/dowiz-canvas` and `crates/dowiz-hub-wasm`
  ([ui-room](../ui-room/CONTEXT.md)).
- No CI job in `.github/workflows/ci.yml` tests this crate; the job named `wasm32` builds `workers/api` for
  wasm32, not this folder (`.github/workflows/ci.yml:201-211`).
- Last commit touching `wasm/`: 2026-09-06.

## Nouns

| Noun | Where | What |
|---|---|---|
| the bridge | `wasm/src/lib.rs` | by its own description: exposes the engine's composed frame and a graph-Laplacian field to JavaScript |
| the demo | `wasm/demo/` | six files: a page and scripts that load the bridge |

Read from the manifest and the `lib.rs` header only.

## What still touches it

- depends on: `dowiz-engine` and `dowiz-kernel` by path (`wasm/Cargo.toml`)
- depended on by: one file of `web/` and one of `engine/` name it ([modules](../../effects/modules.md), section
  `wasm`)

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `wasm/` | one leftover crate | "the wasm" in most of the tree means the Worker's own build, or the committed `board.wasm`, `tablet.wasm`, `verify.wasm` |
| `agent-governance-wasm/` | another leftover crate, in [agent-lane](../agent-lane/AGENTS.md) | this one |
