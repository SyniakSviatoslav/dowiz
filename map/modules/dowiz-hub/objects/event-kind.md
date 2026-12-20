---
type: object
cluster: dowiz-hub
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-hub/src/event.rs
description: live - `EventKind`, the eight numbered kinds of order event, spelled in Rust and in the browser
---

# Event kind

`EventKind`: the closed set of things that can happen to an order, each a number stored in the log.

## Why this shape

The number is on disk in every record, so the set is closed and append-only in meaning: a kind's number never
changes. The same numbers are read in the browser, where a replica folds the events it is sent.

## Shape

- `pub enum EventKind`: `crates/dowiz-hub/src/event.rs:15`. `Placed = 1`, `Advanced = 2`, `Paid = 3`,
  `Revealed = 4`, `Noted = 5`, `Checkpoint = 6`, `Amended = 7`, `Forgotten = 8`
- `is_order`, `from_u8`: `crates/dowiz-hub/src/event.rs:70`, `:83`
- `pub struct Event { kind, order_id, order_json, seq }`: `crates/dowiz-hub/src/event.rs:104`
- `pub struct Quarantined { id, at, reason }`, a record this build cannot read: `crates/dowiz-hub/src/event.rs:119`
- the browser's copy of the numbers: `workers/api/public/lib/replica.js:57`

## Connected to

- **owned by:** [order-log](order-log.md)
- **joins:** the kernel's order JSON, carried opaque in `order_json`

## If you change this

- **Hits:** the browser, by a gate: `tools/gates/event-kinds.sh` reads this file and `workers/api/public` and fails
  when a kind exists on one side only (`tools/gates/event-kinds.sh:21-22`). Stored logs: an old record keeps its
  number for ever. The Worker's fold over events (`workers/api/src/fold.rs`).
- **Does not hit:** `dowiz-core`'s order machine events. Those are the domain's vocabulary; this enum is the log's
  envelope around the order JSON the machine produced.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | writes each kind, folds them |
| `ui-lib` (`replica.js`) | folds the kinds it is sent |

## See

- Source: [event.rs](../../../../crates/dowiz-hub/src/event.rs)
