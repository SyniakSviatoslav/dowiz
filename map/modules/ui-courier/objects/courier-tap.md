---
type: object
cluster: ui-courier
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/courier/app.js
description: live - one courier action: sent with a key minted at the tap, kept on the phone only when the network never carried it
---

# Courier tap

A courier tap: one action a courier takes on an order (accept, pick up, deliver), sent now or kept for later.

## Why this shape

A courier works where the network drops. A server that ANSWERED is never queued: a 409, 403 or 400 is a decision,
and repeating it gives the same decision; only a request the network never carried is a tap the phone still
holds (`workers/api/public/courier/app.js:379-384`). To tell the two apart, a failed request carries `e.offline`
or `e.status` (`workers/api/public/courier/app.js:290-295`).

## Shape

- `api(path, opts, retried)`: `workers/api/public/courier/app.js:296`
- `tapped(path, { body, tag })`: mints `newKey()`, posts, queues on `e.offline`
  (`workers/api/public/courier/app.js:385-386`)
- `tag` names the action and the order (`accept:<id>`, `pickup:<id>`), so a waiting tap can be found per order
  (`workers/api/public/courier/app.js:377`, `:732`, `:1042`)
- how a write ended is one notice: `notice`, `unlessToasted` from `lib/outcome-logic.js`
  (`workers/api/public/courier/app.js:15`)

## Connected to

- **joins:** [outbox](../../ui-lib/objects/outbox.md); [order-status](../../dowiz-core/objects/order-status.md),
  decided on the server; [session-renewal](../../ui-lib/objects/session-renewal.md)
- **the same idea written again in:** [room-wire](../../ui-room/objects/room-wire.md), whose header names this
  file as its model

## If you change this

- **Hits:** taps already queued on couriers' phones replay with the path and body they were stored with. The
  e2e journeys drive the ids `screens.js` lists. A changed status code for a refusal changes whether a tap is
  kept or reported.
- **Does not hit:** the room's and the console's wrappers.

## Surfaces

| Surface | Role |
|---|---|
| `ui-courier` | every write |
| `worker-api` | `/api/courier/orders/:id/...` |

## See

- Source: [app.js](../../../../workers/api/public/courier/app.js)
