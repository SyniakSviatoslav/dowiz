# loose-ts: what it is and why it is a ghost

## Why ghost

- The root `CLAUDE.md` states the TypeScript frontend and its build stack were removed; there is no root
  `package.json` or TypeScript config that would compile these folders (the tracked root files hold none).
- No gate, workflow step in `ci.yml`, or deploy step names them.
- They import only each other: for example `arc/OrderArcSystem.ts` and `offline/OfflineQueue.ts` import
  `expanded-types.ts` (their first lines).
- `agent-governance/index.ts` was replaced, by the header of the crate that replaced it
  ([agent-lane](../agent-lane/CONTEXT.md)), which is itself leftover.

"Ghost" means: it reads like part of the product and is not. Nothing was run to confirm they still compile.

## Nouns

| Noun | Where | Lines | Resembles the live |
|---|---|---|---|
| shared types | `expanded-types.ts` | 152 | nothing: the product's shared words are generated into `lib/vocab.js` ([vocab](../ui-lib/objects/vocab.md)) |
| order arc | `arc/OrderArcSystem.ts` | 129 | [order-status](../dowiz-core/objects/order-status.md), which is the authority |
| offline queue | `offline/OfflineQueue.ts` | 279 | [outbox](../ui-lib/objects/outbox.md) |
| geo engine | `geo/GeoEngine.ts`, one shader | 515 | the apps' map scripts under `workers/api/public` |
| microphysics, pointer, haptics | `microphysics/` (seven files, two shaders) | | the storefront's `motion.js` and `sea.js` |
| mode controller, environment sensor | `mode/ModeController.ts`, `environment/EnvironmentSensor.ts` | | the apps' theme handling |
| agent governance | `agent-governance/index.ts`, `agent-governance/index.test.ts` | 352 | nothing deployed |
| a particle demo | `webgl/particle-cloud/` | | nothing deployed |

## What still names them

A text search for `OrderArcSystem`, `OfflineQueue` and `packages/` outside `map/`, `docs/` and `packages/` found:
`e2e/tests/flow-order-lifecycle-trace.spec.ts` (the leftover TypeScript suite, [e2e](../e2e/CONTEXT.md)), three
scripts under `.agents/skills/`, and two old audit JSON files. None is live.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `offline/` | a dead queue | "offline" in the product: the outbox, the service workers, the kitchen tablet |
| `geo/` | a dead engine | `dowiz_core::eta` and the Worker's `eta.rs` |
| `agent-governance/` | dead TypeScript | `agent-governance-wasm/`, the leftover crate |
| `webgl/` | one demo | the canvas board draws with Canvas2D ([canvas-board](../ui-room/objects/canvas-board.md)) |
