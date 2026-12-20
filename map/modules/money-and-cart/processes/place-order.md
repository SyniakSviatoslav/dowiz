---
type: process
status: verified
verified: 2026-12-20 @ 7236a697
consumes: [../objects/cart/store-cart.md, ../objects/prices/product-price.md, ../objects/prices/delivery-fee.md, ../objects/money/tax-law.md]
produces: [../objects/cart/kernel-order.md]
---

# place-order

A browser cart is re-priced on the server from the catalogue and written as an order envelope with one total.

## Input, movement, output

Input: product ids, option ids and quantities from the browser. Movement: the Worker prices the lines, adds fee
and tip, the kernel builds the order, a discount and the tax stamp settle the total. Output: an order envelope
whose `total` is the amount owed, in the venue's currency.

## Why this shape

The browser's numbers are for display. If the server trusted them a customer could set a price; if two server
paths priced separately they would disagree, which they once did
(`workers/api/src/services/ordering/pricing.rs:3-19`).

## Steps

1. The browser sends its lines, each with a `unit_price` the server discards:
   `workers/api/public/store/checkout.js:392`, `:407`.
2. The Worker asks the venue's object for the catalogue records of those ids:
   `workers/api/src/storefront.rs:504`, `workers/api/src/services/ordering/basket.rs:68-80`.
3. `price_basket` returns lines and `subtotal`, or a refusal: `workers/api/src/storefront.rs:567-578`.
4. Minimum order is checked, then the fee is decided on the undiscounted subtotal:
   `workers/api/src/storefront.rs:620`, `:626-631`.
5. The kernel builds the order from the priced lines and recomputes the subtotal:
   `workers/api/src/storefront.rs:740`, `crates/dowiz-core/src/domain.rs:147-157`.
6. The tip is bounded, and `total = subtotal + fee + tip` goes into the envelope:
   `workers/api/src/storefront.rs:798-802`, `:841-849`.
7. A promo rewrites `total` as `subtotal - cut + fee + tip`: `workers/api/src/command/place.rs:178-183`.
8. A venue with a tax rate gets the tax block, which checks the parts against the total and writes the final
   `total`: `workers/api/src/command/place.rs:205-212`,
   `workers/api/src/services/ordering/tax_block.rs:49`, `:76`.

## If you change this

- **Hits:** the browser's totals block, which repeats steps 4, 6 and 7 for display
  (`workers/api/public/store/cart.js:126-133`); every reader of `envelope["total"]`, including
  [take-payment](take-payment.md).
- **Does not hit:** `Money`, `Cart`, `PriceCatalog` or `estimate_order_total`; none is on this path.

## See

- Source: [storefront.rs](../../../../workers/api/src/storefront.rs), [place.rs](../../../../workers/api/src/command/place.rs)
