---
type: object
cluster: ui-room
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/room/net.js
description: live - `net.js`, the room app's session, reads that say how they failed, and writes keyed at the tap and queued when offline
---

# Room wire

The room's wire: one module through which the room app reads and writes.

## Why this shape

A read says which kind of failure it was (`e.offline`, the network never carried it; `e.status`, the server said
no). Every write carries an `Idempotency-Key` minted at the tap; a write the network never carried is queued
under THAT key, because its answer may have been lost after it landed; a write the server answered is never
queued, since a 409 is a decision (`workers/api/public/room/net.js:3-10`).

## Shape

- `API = '/api'`; session under `dw_room_session`, the last room under `dw_room_last`
  (`workers/api/public/room/net.js:14-16`)
- the session: `{ jwt, staff: { id, locationId, role, caps, expiresMs } }`, dropped when expired
  (`workers/api/public/room/net.js:18-24`)
- exports used by `app.js`: `api`, `write`, `session`, `lastRoom`, `OUT`, `hooks`
  (`workers/api/public/room/app.js:13`)
- imports `createOutbox`, `newKey` from `lib/outbox.js` and the safe storage helpers from `store/storage.js`
  (`workers/api/public/room/net.js:11-12`)

## Connected to

- **joins:** [outbox](../../ui-lib/objects/outbox.md); [principal](../../worker-api/objects/principal.md), whose
  staff capabilities arrive as `caps`; [session-renewal](../../ui-lib/objects/session-renewal.md)
- **looks like but is not:** the courier app's `api` and `tapped`, the same shape written separately in
  `workers/api/public/courier/app.js`

## If you change this

- **Hits:** every room screen. The stored session shape is read by an app version already open on a tablet.
  Capability names are strings matched in `logic.js` (`open_till` at `workers/api/public/room/logic.js:37`) against
  what the Worker signs. It imports a storefront file, so a change to `store/storage.js` reaches the room.
- **Does not hit:** the canvas board, which has its own feed (`canvas/feed.js`).

## Surfaces

| Surface | Role |
|---|---|
| `ui-room` | every DOM screen |
| `worker-api` | the `/api/staff/...` routes |

## See

- Source: [net.js](../../../../workers/api/public/room/net.js)
