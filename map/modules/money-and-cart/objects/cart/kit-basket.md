---
type: object
cluster: cart
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: workers/api/public/kit/basket.js
description: live - the second browser cart, of the kit UI under /kit/
---

# Kit basket

The basket of the kit UI (`workers/api/public/kit/`): lines in `localStorage` under `dowiz.basket.v1`, each
holding its own `cents` and `qty`.

## Why this shape

It is "the list of what they intend to buy, on their own device" and explicitly not an order
(`workers/api/public/kit/basket.js:8-11`). Unlike the store cart, a line stores its price when added.

## Shape

- storage keys and two seeded demo lines: `workers/api/public/kit/basket.js:31-41`
- `lines`, `count`, `subtotalCents`, `add`, `setQty`, `remove`, `clear`, `onChange`: `:99-136`
- order placement: `workers/api/public/kit/data.js:267`
- money shown through `formatMoney`, with a `$` and divide-by-100 fallback when the venue's currency is unknown:
  `workers/api/public/kit/screens/cart.js:74-75`

## Connected to

- **joins:** [basket-pricer](basket-pricer.md), [browser-money](../money/browser-money.md)
- **looks-like-but-is-not:** [store-cart](store-cart.md); the names `cents` here mean minor units of any currency

## If you change this

- **Hits:** `workers/api/public/kit/data.js`, `kit/parts.js`, `kit/screens/cart.js`, `item-details.js`,
  `review-summary.js`, `kit/sw.js`; `kit/basket.ts` beside it.
- **Does not hit:** the storefront at a venue's root, which uses the store cart.

Not established: which venues, if any, send customers to `/kit/`. It is served and wired to the order route.

## Surfaces

| Surface | Role |
|---|---|
| customer's browser | writes, reads |

## See

- Source: [basket.js](../../../../../workers/api/public/kit/basket.js)
