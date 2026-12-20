# engine: what it is and why it is leftover

## Why leftover

- The deployed Worker's manifest links three local crates: the kernel, the hub and the core
  (`workers/api/Cargo.toml:29-36`). `dowiz-engine` is not among them, and no file under `workers/api/public`
  loads a wasm built from it.
- CI tests it in the job whose comment reads "Tested, not served to a venue"
  (`.github/workflows/ci.yml:289`, `:304`).
- Last commit touching `engine/`: 2026-09-06.

## Nouns

| Noun | Where | What |
|---|---|---|
| the engine core | `engine/src/lib.rs` | by its own description: a zero-copy numeric bridge, a structure-of-arrays store with a particle pool, a fixed-timestep accumulator; pure Rust with no external crates by default (`engine/Cargo.toml`) |
| field frame | `engine/src/field_frame.rs` | composes the field into pixels; the `wasm` crate exposes it |
| shaders | three `.wgsl` files under `engine/src` | GPU code; the GPU features are declared seams |
| the zero-dependency allowlist | `engine/ZERO-DEP-ALLOWLIST.txt` | what the crate may depend on |

The four rows were read from the crate's manifest, its `lib.rs` header and file names; the 45 source files were
not read.

## What still touches it

- depends on: `dowiz-kernel` by path (`engine/Cargo.toml`), so a kernel change can break this crate's build; CI's
  `legacy-crates` job would show it
- depended on by: `apps/courier` ([apps-courier](../apps-courier/AGENTS.md)), `wasm/` ([wasm](../wasm/AGENTS.md)),
  `tools/shell-spike` ([modules](../../effects/modules.md), section `engine`)

## Names that mislead

| Name | Here | Also |
|---|---|---|
| "engine" | this render crate | `crates/dowiz-canvas`, the scene engine that IS deployed ([canvas-board](../ui-room/objects/canvas-board.md)) |
| `engine/src/checkout.rs`, `clock.rs` | render-side files | the product's checkout and clock live in the Worker and the apps |
