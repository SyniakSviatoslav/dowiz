---
type: object
cluster: ui-lib
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/lib/outbox.js
description: live - `outbox.js`, the offline write queue: taps kept in IndexedDB and replayed in order with an idempotency key
---

# Outbox

The outbox: a write made without signal is queued on the device and sent later, in order, exactly once in effect.

## Why this shape

A courier's actions on one order are a sequence, not concurrent edits; the server's state machine refuses an
illegal step and an `Idempotency-Key` makes a replay the same answer, so a queue that drains in order and
believes a refusal needs no merge logic (`crates/dowiz-canvas/HOST-LIBS.md:30-40`). The comments of this file
live in that document; the script itself is shipped stripped (`workers/api/public/lib/outbox.js:1`).

## Shape

- IndexedDB database `dowiz.outbox`, store `queue`: `workers/api/public/lib/outbox.js:3-5`
- `MAX_QUEUE = 64`; retried statuses 408, 425, 429, 500, 502, 503, 504; six tries with backoff from 2 s to 120 s:
  `workers/api/public/lib/outbox.js:7-11`
- `newKey()`, `createOutbox({ name, authorize, onChange, onSent, onDropped, fetchImpl, now })`:
  `workers/api/public/lib/outbox.js:13`, `:56`
- each entry is sent with its stored `method`, `route`, `body` and the header `idempotency-key`
  (`workers/api/public/lib/outbox.js:129-134`); a 409 carrying a retry-after is waited on, not dropped
  (`workers/api/public/lib/outbox.js:150-154`)

## Connected to

- **joins:** the Worker's idempotency store (`workers/api/src/idempotency/`);
  [request-body](../../worker-api/objects/request-body.md), since a queued body is parsed strictly when it lands
- **looks like but is not:** `workers/api/src/outbox.rs`, the SERVER's outbox of side effects to deliver

## If you change this

- **Hits:** entries already queued on devices: an entry holds a route and a body written by an older build, so a
  renamed route or a tightened body struct meets it later. The header name is read by the Worker. Importers:
  `ui-room` 3 files, `ui-courier` 2, `ui-admin` 1, and one file each under `e2e` and `tools/`
  ([consumers](../effects/consumers.md), row `lib/outbox.js`). `crates/dowiz-canvas/HOST-LIBS.md` documents it and
  must move with it.
- **Does not hit:** reads: a read is never queued.

## Surfaces

| Surface | Role |
|---|---|
| `ui-room`, `ui-courier`, `ui-admin` | queue writes through it |
| `worker-api` | honours the key |

## See

- Source: [outbox.js](../../../../workers/api/public/lib/outbox.js)
- Its comments: [HOST-LIBS.md](../../../../crates/dowiz-canvas/HOST-LIBS.md)
