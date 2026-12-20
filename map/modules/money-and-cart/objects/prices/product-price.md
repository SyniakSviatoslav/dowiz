---
type: object
cluster: prices
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: workers/api/src/catalog_edit.rs
description: live - the price field of a dish record and the option deltas on top of it
---

# Product price

The `price` field of a product record in the venue's catalogue: an integer in the venue's minor units, plus the
price deltas of chosen options. Product word: what a dish costs.

## Why this shape

The price lives on the catalogue record the venue's object holds, and an order line copies the name and unit price
it was placed at, so a later edit does not rewrite old orders
(`workers/api/src/services/ordering/pricing.rs:30-32`).

## Shape

- written by the owner's dish route: `price: i64`, refused below zero:
  `workers/api/src/catalog_edit.rs:69`, `:98-99`, `:122`
- read by the pricer as a JSON integer at or above zero; absent means refusal, never zero:
  `workers/api/src/services/ordering/pricing.rs:133-135`
- options: `dowiz_hub::modifiers::price` validates the selection and returns the delta:
  `crates/dowiz-hub/src/modifiers.rs:245`
- optional per-dish tax rate `vat_ppm`: `workers/api/src/services/ordering/pricing.rs:170-180`
- the record carries no currency; the venue's `currency_code` gives the number its unit
  (`workers/api/src/storefront.rs:677`)

## Connected to

- **joins:** [basket-pricer](../cart/basket-pricer.md), [store-cart](../cart/store-cart.md) (`p.price` and
  `priceDelta` in `lineUnit`)
- **looks-like-but-is-not:** `PriceEntry` and `PriceableLeaf` of [price-catalog](price-catalog.md)

## If you change this

- **Hits:** `price_basket` and its four callers; `lineUnit` in the browser; every catalogue record already
  stored.
- **Does not hit:** orders already placed; they hold their own `unit_price`.

Not walked in this audit: other writers of `price` (catalogue import, bulk edit, the owner console's typed-amount
parsing). Grep `"price"` under `workers/api/src/services/catalogue` and `workers/api/public/admin` before
changing the field's unit or type.

## Surfaces

| Surface | Role |
|---|---|
| owner console | writes |
| storefront, kit, room, pricer | read |

## See

- Source: [catalog_edit.rs](../../../../../workers/api/src/catalog_edit.rs)
