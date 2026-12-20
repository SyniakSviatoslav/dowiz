---
type: object
cluster: edge
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/src/edge.rs
description: live - `Call`, `Reply`, `Ctx`, `Env`, `Stub`: the platform's types behind enums with an in-memory arm for tests
---

# Route seam

The route seam: the request, the answer and the platform bindings a handler touches, as the Worker's own types.

## Why this shape

Each type is an enum whose `Live` arm is the platform call and whose `Mem` arm, in tests only, is a world of
in-process objects running the real `HubImages`. Handler files import these under the platform's names, so their
bodies are unchanged and the whole route surface runs under native tests (`workers/api/src/edge.rs:1-9`). Bindings
with no native meaning are reached through `Env::live`, which refuses in memory instead of pretending.

## Shape

- `Call` (the request), `RequestInit`, `Reply` (the answer): `workers/api/src/wire.rs:27`, `:127`, `:153`
- `Env`, `ObjectNamespace`, `ObjectId`, `Stub`, `Ctx<D>`, `Date`: `workers/api/src/edge.rs:30`, `:94`, `:102`,
  `:144`, `:184`, `:251`
- `run(req, ctx, handler)`, the one adapter in the router: `workers/api/src/edge.rs:291`
- `Stub::relay`, which pipes an object's answer through without reading its body: `workers/api/src/edge.rs:175`
- `Env::secret`, `var`, `durable_object`, `kv`, `bucket`, `live`: `workers/api/src/edge.rs:45-87`
- `fetch`, `cache_get`, `cache_put`: `workers/api/src/edge.rs:241`, `:272`, `:282`

## Connected to

- **owned by:** the `edge` cluster
- **joins:** [route-table](route-table.md), [venue-object](venue-object.md) (the `Mem` arm runs it)
- **looks like but is not:** `worker::Request` and `worker::Response`; a handler file's `Request` is usually `Call`
  under that name

## If you change this

- **Hits:** every handler: 307 files outside the `edge` cluster name it ([clusters](../effects/clusters.md), `edge`).
  A method added to `Call` or `Reply` needs both arms, or route tests stop compiling. `tools/gates/strict-body.sh`
  treats `Call` as a request when it checks that no handler calls `.json(`.
- **Does not hit:** the browser: nothing here is a wire shape. The object's storage format is
  [venue-object](venue-object.md)'s.

## Surfaces

| Surface | Role |
|---|---|
| every Worker cluster | imports these types |

## See

- Source: [edge.rs](../../../../workers/api/src/edge.rs), [wire.rs](../../../../workers/api/src/wire.rs)
