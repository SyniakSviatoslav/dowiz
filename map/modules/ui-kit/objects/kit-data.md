---
type: object
cluster: ui-kit
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/kit/data.js
description: live - `data.js`, the kit's one module that asks the Worker: the same public venue routes the storefront uses, reshaped for the kit's screens
---

# Kit data

The kit's data module: every request the kit makes, and the reshaping of the answers into what its screens draw.

## Why this shape

The kit's frames ship with a designer's content, which stays as each screen's fallback; this module asks the
endpoint the storefront already uses and hands back records in the shape the screens already draw, and says so
when there is no venue (`workers/api/public/kit/data.js:3-10`). One menu request per language is kept for the
life of the page, because three screens asking separately is three chances to disagree about a price
(`workers/api/public/kit/data.js:31-34`).

## Shape

- `SLUG`: which venue, by the same rule as the storefront, restated here
  (`workers/api/public/kit/data.js:17-21`)
- `menu(lang)`, `dishes`, `catalogue`, `dishById`, `venue`, `formatMoney`
  (`workers/api/public/kit/data.js:36`, `:70`, `:115`, `:150`, `:155`, `:66`)
- `call(path, init)`: `/api/public/locations/<slug><path>` with the customer's bearer
  (`workers/api/public/kit/data.js:201-205`)
- groups over `call`: `reservations`, `threads`, `wallet`, `orders`, `eta`
  (`workers/api/public/kit/data.js:232`, `:241`, `:249`, `:266`, `:311`)
- `orders.place` posts to `/orders`, the same endpoint as the storefront; the hub re-derives every price
  (`workers/api/public/kit/data.js:262-267`)
- `requestId()`: a key per attempt (`workers/api/public/kit/data.js:224`); its only caller is
  `workers/api/public/kit/screens/booking.js:271`

## Connected to

- **joins:** [kit-basket](../../money-and-cart/objects/cart/kit-basket.md);
  [route-table](../../worker-api/objects/route-table.md), the public routes;
  [reservation](../../dowiz-core/objects/reservation.md); [thread](../../dowiz-core/objects/thread.md)
- **a second copy of:** the storefront's venue-from-host rule (`workers/api/public/app.js`), by its own comment
- **differs from the storefront:** the string `Idempotency` does not occur under `kit/`, so the kit's order
  placement sends no key, where the storefront sends one ([order-key](../../ui-store/objects/order-key.md)). Read
  from the code; not run.

## If you change this

- **Hits:** every kit screen that shows real data. A change to a public venue route's answer has two readers: the
  storefront and this module. The kit reads the Worker's menu route directly and does not use the published menu.
- **Does not hit:** the storefront.

## Surfaces

| Surface | Role |
|---|---|
| `ui-kit` | every wired screen |
| `worker-api` | `/api/public/locations/:slug/...`, `/api/order/:id` |

## See

- Source: [data.js](../../../../workers/api/public/kit/data.js)
