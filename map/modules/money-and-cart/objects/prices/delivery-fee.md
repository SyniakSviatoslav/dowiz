---
type: object
cluster: prices
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: workers/api/src/services/ordering/fulfilment.rs
description: live - the fee an order pays for its trip, and its browser copy
---

# Delivery fee

`fulfilment::fee(kind, subtotal, free_over, delivery_fee)`: zero above the free threshold, zero when nothing
leaves the building, otherwise the venue's flat fee.

## Why this shape

The fee buys a courier's trip, so a pickup or a table pays none. The kind check is an allow-list (`delivery`
only), so a new kind pays nothing until someone decides otherwise
(`workers/api/src/services/ordering/fulfilment.rs:69-74`).

## Shape

- `leaves_the_building`: `workers/api/src/services/ordering/fulfilment.rs:73-75`
- `fee`: threshold first, for every kind: `:83-89`
- called once, on the undiscounted subtotal: `workers/api/src/storefront.rs:626-631`, `:837-841`
- browser copy `tripFee`: `workers/api/public/store/how.js:53-58`, used by `deliveryFee`
  (`workers/api/public/store/state.js:121`)

## Connected to

- **joins:** [basket-pricer](../cart/basket-pricer.md) (the subtotal), the tax stamp (the fee is taxed at the
  venue's fee rate, `workers/api/src/services/ordering/tax_block.rs:48`)
- **looks-like-but-is-not:** `money::compute_delivery_fee` of
  [order-total-estimate](../money/order-total-estimate.md), a mirror with distance tiers that the Worker does not
  call

## If you change this

- **Hits:** `workers/api/src/storefront.rs:626`; the total in the order envelope (`:841-849`); the tax stamp.
- **Hits, by hand:** `tripFee` in `workers/api/public/store/how.js` and its test `how.test.mjs`. The comment
  there says the shown number equals the charged one "only because both sides compute it this way" (`:50-52`).
- **Does not hit:** room payments and tips; the fee is fixed at placement.

## Surfaces

| Surface | Role |
|---|---|
| storefront checkout route | reads |
| storefront cart in the browser | shows its copy |

## See

- Source: [fulfilment.rs](../../../../../workers/api/src/services/ordering/fulfilment.rs)
