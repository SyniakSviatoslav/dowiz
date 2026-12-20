---
type: object
cluster: ui-room
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/room/canvas/tablet.js
description: live - the kitchen tablet's local stock log and order rail: Rust rules in a committed wasm, synced by gluing onto the hub's tip
---

# Kitchen tablet

The kitchen tablet: a device that keeps the venue's stock log as of the last sync, appends its own movements
offline, and later sends only those.

## Why this shape

Every rule is Rust's: `tablet.wasm` is `crates/dowiz-hub-wasm` built with the feature `tablet`, a C surface over
`dowiz_hub::glue::tablet`, the same code the venue's object glues with; the script only moves bytes into the
module, into IndexedDB and onto the wire (`workers/api/public/room/canvas/tablet.js:5-7`). A 409 means the hub no
longer holds the tablet's base; the tablet restarts from the hub's whole log and carries its own records on top
(`workers/api/public/room/canvas/tablet.js:9-11`).

## Shape

- the wasm's exports: `bw_tab_record`, `bw_tab_tail`, `bw_tab_rebase`, `bw_tab_items`, and for the order rail
  `bw_tab_order`, `bw_tab_order_rail`, `bw_tab_order_tail` (`crates/dowiz-hub-wasm/src/tablet.rs:10-24`)
- the stock sync: `POST /api/staff/stock/glue` (`workers/api/src/lib.rs:421`)
- the order rail: open tickets as last read and the taps taken offline, each decided by the order machine in the
  module; sync `POST /api/staff/orders/glue` (`workers/api/src/lib.rs:422`); a refused tap comes back as a
  decision; no guest data is kept (`workers/api/public/room/canvas/tablet.js:13-18`)
- built by `crates/dowiz-hub-wasm/tablet.sh:68`, promoted to `canvas/tablet.wasm` with `tablet.wasm.src`
  (`crates/dowiz-hub-wasm/tablet.sh:72-73`)

## Connected to

- **joins:** `dowiz_hub::glue` and `dowiz_hub::stock` (the hub's side);
  [event-log](../../einfile/objects/event-log.md), the layout the tablet appends in;
  [order-status](../../dowiz-core/objects/order-status.md), decided inside the module
- **looks like but is not:** [outbox](../../ui-lib/objects/outbox.md): the outbox replays requests, the tablet
  merges logs

## If you change this

- **Hits:** the wasm is a COMMITTED binary. Any change under `crates/` moves its source digest, and the deploy
  refuses to upload when `tablet.wasm.src` differs from the digest of the sources
  (`tools/deploy/deploy.sh:88-93`): rebuild with `sh crates/dowiz-hub-wasm/tablet.sh` and commit. The two glue
  routes and their contracts (`workers/api/src/services/operations/stock/glue.rs`,
  `workers/api/src/services/operations/orders/glue.rs`). A tablet in a kitchen runs the previous module against
  the new hub until it reloads.
- **Does not hit:** the room's DOM screens.

## Surfaces

| Surface | Role |
|---|---|
| `ui-room` | hosts the module |
| `dowiz-hub` | the rules inside it |
| `worker-api` | the two glue routes |
| `gates-deploy` | the digest check |

## See

- Source: [tablet.js](../../../../workers/api/public/room/canvas/tablet.js), [tablet.rs](../../../../crates/dowiz-hub-wasm/src/tablet.rs)
