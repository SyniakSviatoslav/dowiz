# apps-courier: what it is and why it is leftover

## Why leftover

- Nothing deployed links or serves it: the Worker's manifest names the kernel, the hub and the core only
  (`workers/api/Cargo.toml:29-36`), and the deployed courier app is the JavaScript under
  `workers/api/public/courier/`.
- CI tests it under "Tested, not served to a venue" (`.github/workflows/ci.yml:289`, `:305`).

## Nouns

| Noun | Where | What |
|---|---|---|
| the courier surface | `apps/courier/src/lib.rs` | by its own description: a rendered, voice-primary courier app on wgpu, offline-clean |
| render pipeline | `apps/courier/src/render.rs`, `apps/courier/tests/render_pipeline.rs` | drawing through the engine crate |
| types | `apps/courier/src/types.rs` | its own records |

Read from the manifest, the `lib.rs` header and file names; the 8 source files were not read.

## What still touches it

- depends on: `dowiz-engine` by path (`apps/courier/Cargo.toml`), and through it the kernel
- depended on by: nothing found. Two files of `ui-courier` match the text pattern `dowiz-courier`
  ([modules](../../effects/modules.md)); that is the product's name in strings, not a use of this crate

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `apps/courier` | a native Rust crate, not deployed | `workers/api/public/courier/`, the deployed app |
| `apps/` | holds this one crate | the root `CLAUDE.md` says there is no `apps/api` or `apps/web` any more |
