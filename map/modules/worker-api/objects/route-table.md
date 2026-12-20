---
type: object
cluster: edge
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/src/lib.rs
description: live - the one chain of 269 route registrations, built apart from the request so a test can build it
---

# Route table

The route table: every URL the Worker answers, as one chained expression in `router`.

## Why this shape

The table is built by a function generic over a `Routes` trait, apart from any request, so a native test builds
it and finds two conflicting routes there instead of on the first live request
(`workers/api/src/lib.rs:321-324`). Each call is one route under one method; the chain uses no catch-all
(`workers/api/src/routes_table/dispatch.rs:34-36`).

## Shape

- `pub(crate) fn router<R: Routes>(r: R) -> R`: `workers/api/src/lib.rs:324`
- `trait Routes` with `get`, `get_async`, `post_async`, `put_async` and the like:
  `workers/api/src/routes_table/dispatch.rs:36`
- a line is `.post_async("/api/...", |r, c| edge::run(r, c, handler))`, or with `routed(Kind::X)` as the handler
  when the request runs inside the venue's object (`workers/api/src/lib.rs:325-328`)
- `route` dispatches it with the request's clock in `Req { now_ms }` (`workers/api/src/lib.rs:298-312`)
- `/` is not in the table: `serve_root` answers it by Host (`workers/api/src/lib.rs:246`)
- every route, by cluster, with its line: [routes](../effects/routes.md)

## Connected to

- **owns:** the path of every handler; path parameters (`:slug`, `:id`)
- **joins:** [route-seam](route-seam.md), which every converted line goes through; [venue-object](venue-object.md)
  for `routed` lines
- **looks like but is not:** the object's own router (`workers/api/src/hubdo/route.rs:15`), which answers
  `/fold/...` inside the Durable Object

## If you change this

- **Hits:** the browser apps call these paths as strings, so a renamed path breaks its callers without a compile
  error; `tools/gates/body-fields.mjs` matches browser senders to routes and their body structs. The table's own
  tests (`workers/api/src/routes_table/tests.rs`). A `routed` line also needs its `Kind` and the parameters that
  kind carries (`workers/api/src/hubdo/command.rs:47`, `:128`). Files under `e2e/` call paths by name; no file
  under `workers/watch/src` holds `/api/`.
- **Does not hit:** static files: `workers/api/public/` is served by the platform's assets binding
  (`workers/api/wrangler.toml:111-112`), not by a route.

## Surfaces

| Surface | Role |
|---|---|
| every `ui-*` module | calls paths from this table |
| `e2e` | calls paths from this table |

## See

- Source: [lib.rs](../../../../workers/api/src/lib.rs)
- Generated: [routes](../effects/routes.md)
