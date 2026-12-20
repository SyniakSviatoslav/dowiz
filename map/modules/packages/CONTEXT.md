# packages: what it is and why it is a ghost

## Why ghost

- The root `CLAUDE.md` says "there is no `apps/api`, `apps/web`, or `packages/` anymore"; the folder is still
  tracked with 22 files.
- `packages/platform/package.json` depends on a sibling as `workspace:*`, and the repository root has no
  `package.json`, workspace file or TypeScript config to resolve that (checked: the three files are absent at
  the root).
- No gate, workflow step in `ci.yml`, or deploy step names `packages/`.
- Last commit touching it: 2026-10-31. What that commit changed was not read.

## Nouns

| Noun | Where | Resembles the live |
|---|---|---|
| environment settings | `packages/config/src/index.ts`, `packages/config/src/verify-env.ts` | the Worker's `[vars]` in `workers/api/wrangler.toml` |
| preflight evaluation | `packages/core/preflight/evaluatePreflight.ts` and its test | nothing identified |
| token and tenant | `packages/platform/src/auth/jwt.ts`, `packages/platform/src/auth/tenant.ts` | [principal](../worker-api/objects/principal.md), [place](../worker-api/objects/place.md): the authorities |
| message bus, queue and routing providers | `packages/platform/src/message-bus.ts`, `queue-provider.ts`, `routing-provider.ts`, `stubs.ts` | the Worker's own notify and routing code |
| notify test scripts | `packages/platform/test-notify.ts`, two `.cjs` files, two tests | nothing deployed |

Read from file names and one `package.json`; no source file was opened.

## What still names them

A text search for the package names outside `map/`, `docs/` and `packages/` found one script under
`.agents/skills/` and one old audit JSON at the root. None is live.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `packages/platform` | a dead TypeScript package | `workers/api/src/platform.rs` and `workers/api/public/platform/`, both live |
| `packages/core` | a dead package | `crates/dowiz-core`, the live rule library |
| "tenant" | this package's word | the product says venue, location or place ([place](../worker-api/objects/place.md)) |
