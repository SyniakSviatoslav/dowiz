---
type: object
cluster: cart
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: workers/api/src/services/ordering/pricing.rs
description: live - the one function that decides what a basket costs
---

# Basket pricer

`services::ordering::pricing`: `price_basket`, `Want`, `Line`, `Basket`, `Refusal`. Product word: the price of an
order. This, not the kernel cart or `PriceCatalog`, is what a customer is charged from.

## Why this shape

Checkout and promo preview once had a pricer each and disagreed (`workers/api/src/services/ordering/pricing.rs:3-19`).
It is pure: the catalogue arrives as a lookup closure (`:21-22`). The browser's own `unit_price` is not a field
of `Want`, so it cannot be believed (`:94-101`).

## Shape

- `Line` (`unit_price`, `vat_ppm`, `quantity`, `name`, `station`): `workers/api/src/services/ordering/pricing.rs:28-46`
- `Basket { lines, subtotal }`: `:50-53`; `Refusal` and its HTTP status: `:61-92`
- `price_basket`: quantity 1 to 99 (`:117`), unknown, unavailable or unpriced dish refused (`:120-135`), options
  priced by `dowiz_hub::modifiers::price` (`:139-140`), unit floored at zero and summed (`:148-149`)

## Connected to

- **joins:** [product-price](../prices/product-price.md) (its input), [tax-law](../money/tax-law.md) (`vat_ppm`),
  [kernel-order](kernel-order.md) (receives the priced lines)
- **looks-like-but-is-not:** `basket::Basket`, the catalogue nodes fetched for a basket
  (`workers/api/src/services/ordering/basket.rs:44`); [kernel-cart](kernel-cart.md)

## If you change this

- **Hits:** all four callers: storefront checkout (`workers/api/src/storefront.rs:567`), promo preview
  (`workers/api/src/services/ordering/preview.rs:61`), offline sale
  (`workers/api/src/services/orders/offline_sale/rules.rs:114`), a line added in the room
  (`workers/api/src/services/orders/room/handlers.rs:73`); the tax stamp, which re-reads `own_rate`
  (`workers/api/src/services/ordering/tax_block.rs:44`).
- **Hits, by hand:** the browser's copy of the unit rule, `lineUnit`
  (`workers/api/public/store/state.js:101-106`); if they differ the cart shows one number and the order another.
- **Does not hit:** the aggregator entry, which takes typed prices and calls the kernel directly
  (`workers/api/src/command/aggregator.rs:169`).

## Surfaces

| Surface | Role |
|---|---|
| storefront, kit, room and offline-sale routes | read |

## See

- Source: [pricing.rs](../../../../../workers/api/src/services/ordering/pricing.rs)
