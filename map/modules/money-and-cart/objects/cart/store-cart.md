---
type: object
cluster: cart
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: workers/api/public/store/state.js
description: live - the storefront's cart, in the browser's localStorage
---

# Store cart

The cart of the storefront served at a venue's root (`workers/api/src/lib.rs:271` names `/store/index.html`):
`state.cart`, kept in `localStorage` under `dw_cart_<slug>`.

## Why this shape

A cart is an intention on the customer's device, not an order. A line is a dish plus its chosen options, so two
of the same dish with different options are two lines (`workers/api/public/store/state.js:65-66`).

## Shape

- load, save, add: `workers/api/public/store/state.js:70-99`
- `lineUnit(p, mods)`: price plus option deltas, floored at zero: `:101-106`
- `cartLines`, `cartCount`, `subtotal`: `:113-117`; `deliveryFee`: `:121`
- totals shown (`subtotal - cut + fee + tip`): `workers/api/public/store/cart.js:126-133`
- the request body, including a `unit_price` the server ignores: `workers/api/public/store/checkout.js:392`,
  posted at `:407`

## Connected to

- **joins:** [basket-pricer](basket-pricer.md) (the server's answer), [delivery-fee](../prices/delivery-fee.md),
  [browser-money](../money/browser-money.md)
- **looks-like-but-is-not:** [kit-basket](kit-basket.md) (another browser cart, another storage key);
  [kernel-cart](kernel-cart.md)

## If you change this

- **Hits:** `workers/api/public/store/cart.js`, `checkout.js`, `dish.js`, `eta.js`; carts already saved on
  customers' devices under the old shape (a migration for the older `{id: quantity}` shape exists at
  `workers/api/public/store/state.js:72-76`).
- **Does not hit:** what is charged. The server re-prices every line; a changed `lineUnit` changes only what the
  cart displays.

## Surfaces

| Surface | Role |
|---|---|
| customer's browser | writes, reads |
| Worker | reads `product_id`, `modifier_ids`, `quantity` only |

## See

- Source: [state.js](../../../../../workers/api/public/store/state.js)
