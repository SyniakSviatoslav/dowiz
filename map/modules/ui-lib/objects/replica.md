---
type: object
cluster: ui-lib
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/lib/replica.js
description: live - `replica.js`, the console's stored copy of the order queue, with its own fold of order events
---

# Replica

The replica: the orders as the server last described them, kept in this browser with the generation they were
current at, so the console draws at once and keeps drawing offline.

## Why this shape

The kitchen's screen must not go blank on a reload or an outage. The server stays the authority: socket events are
applied locally as a prediction and the next successful read replaces the lot
(`workers/api/public/lib/replica.js:3-17`). Storage may fail; then there is simply no replica
(`workers/api/public/lib/replica.js:19-22`).

## Shape

- key `dowiz.replica.v1` in `localStorage`; `STALE_MS`, 15 minutes: `workers/api/public/lib/replica.js:24`, `:28`
- `load(venue)`, `replace(venue, orders, generation)`, `apply(current, changes, generation)`, `ageOf`, `isStale`,
  `forget`: `workers/api/public/lib/replica.js:43`, `:50`, `:74`, `:124`, `:125`, `:129`
- the order event kinds it folds, by number: Placed 1, Advanced 2, Paid 3, Noted 5, Amended 7
  (`workers/api/public/lib/replica.js:56-63`)
- `apply` returns `null` on a gap or another venue, and never invents an order it has not seen
  (`workers/api/public/lib/replica.js:66-73`)
- the merge is the one the server folds with: a `_x` list deletes keys, objects recurse, the rest is replaced
  (`workers/api/public/lib/replica.js:103-106`)

## Connected to

- **joins:** [event-kind](../../dowiz-hub/objects/event-kind.md); [live-socket](live-socket.md)
- **a second implementation of:** the Worker's fold (`workers/api/src/fold.rs`)

## If you change this

- **Hits:** the kind numbers are held to `EventKind::is_order` by `tools/gates/event-kinds.sh`. The merge rule is
  NOT held to `workers/api/src/fold.rs` by a gate found in this audit: change both. The stored shape is versioned
  only by the key's `v1`: a changed order shape reads old copies until the key changes.
  Importers: 2 files of `ui-admin` ([consumers](../effects/consumers.md), row `lib/replica.js`).
- **Does not hit:** the room, courier and store apps: they do not import it.

## Surfaces

| Surface | Role |
|---|---|
| `ui-admin` | the only importer |

## See

- Source: [replica.js](../../../../workers/api/public/lib/replica.js)
