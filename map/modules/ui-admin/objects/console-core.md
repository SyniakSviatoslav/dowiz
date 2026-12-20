---
type: object
cluster: ui-admin
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/admin/core.js
description: live - `core.js`, the console's one session, one fetch wrapper, one freshness rule, one sheet and one toast
---

# Console core

The console's core: what every screen imports, and where a request, a notice and a cache each have one home.

## Why this shape

The console is a view over server state: the queue, the numbers and the menu are re-read, never accumulated, and
no status chain lives in it (`workers/api/public/admin/core.js:5-7`). Each screen used to keep its own cache and
forget call, and one save remembered to clear it while the next did not; the rule is now one version number that
EVERY landed write bumps, and caches re-read after a bump (`workers/api/public/admin/fresh-logic.js:4-16`). Every
write a person makes ends in one notice from the one wrapper (`workers/api/public/admin/core.js:84-97`).

## Shape

- session: the access token in `sessionStorage` (`dw_at`), the refresh token and the venue in `localStorage`
  (`dw_rt`, `dw_loc`) (`workers/api/public/admin/core.js:43-53`)
- `api(path, opts)`, `post`, `withLoc`: `workers/api/public/admin/core.js:86`, `:143`, `:145`
- a landed write saves the draft and bumps freshness: `workers/api/public/admin/core.js:132`
- polling: `POLL_MS = 15_000`, `POLL_IDLE_MS = 60_000` (`workers/api/public/admin/core.js:34-37`)
- renewal: `renew`, `startRenewal`, `tokenDue` (`workers/api/public/admin/core.js:181-197`)
- money shown: `money`, `moneyEl`, `setCurrency`, `repaintMoney` (`workers/api/public/admin/core.js:212-221`)
- the one toast and the one sheet: `workers/api/public/admin/core.js:245`, `:260`
- shared state `S`: tab, orders, stats, venue, couriers, products, categories
  (`workers/api/public/admin/core.js:56-59`)

## Connected to

- **joins:** [session-renewal](../../ui-lib/objects/session-renewal.md);
  [ui-components](../../ui-lib/objects/ui-components.md); [principal](../../worker-api/objects/principal.md);
  [display-rates](../../money-and-cart/objects/fx/display-rates.md) through `lib/money.js`
- **imports a storefront file:** `store/storage.js` (`workers/api/public/admin/core.js:11`)
- **looks like but is not:** [room-wire](../../ui-room/objects/room-wire.md): the room queues a write the network
  never carried; the console's `api` does not queue

## If you change this

- **Hits:** every one of the console's screens. A cache made with `fresh.cache` depends on writes going through
  `api`; a `fetch` written beside it skips the bump and the notice. The storage keys are read by tabs already
  open. `POLL_MS` multiplies into Worker requests per open console.
- **Does not hit:** the room, courier and storefront apps, which have their own wrappers.

## Surfaces

| Surface | Role |
|---|---|
| `ui-admin` | every screen |
| `worker-api` | `/api/owner/...`, `/api/staff/...`, `/api/auth/...` |

## See

- Source: [core.js](../../../../workers/api/public/admin/core.js), [fresh-logic.js](../../../../workers/api/public/admin/fresh-logic.js)
