---
type: object
cluster: cart
universe: ghost
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/cart.rs
description: ghost - the Rust Cart and format_money; reached only from another ghost
---

# Kernel cart

`dowiz_core::cart`: `Cart`, `CartLine`, `PricedLine` and `format_money`. Named "single kernel authority" for
carts; nothing a customer uses calls it.

## Why this shape

It was a port of two JavaScript carts into one state machine (`crates/dowiz-core/src/cart.rs:1-8`). The header
says both wrappers become thin over it; no JavaScript in this tree imports it, and the browser carts are
[store-cart](store-cart.md) and [kit-basket](kit-basket.md).

## Shape

- `CartLine`, `PricedLine`, `Cart`: `crates/dowiz-core/src/cart.rs:16-37`
- `add` (dedupe on product and options, `saturating_add` on quantity), `remove`, `clear`: `:46-77`
- `price` (takes a lookup by product id only, so options do not change the unit price) and `reconcile`: `:101-140`
- `format_money(minor, decimals, symbol)`: `:145-163`

## Connected to

- **owned-by:** `storefront::Journey` holds one (`crates/dowiz-core/src/storefront.rs:37`, `:183`); see
  [storefront-journey](storefront-journey.md), itself a ghost
- **looks-like-but-is-not:** `wallet::draft::CartLine` (`crates/dowiz-core/src/wallet/draft.rs:44`)

## If you change this

- **Hits:** `crates/dowiz-core/src/storefront.rs` and this file's tests. The facade re-export is
  `kernel/src/lib.rs:51`.
- **Does not hit:** any deployed cart, price or total. `format_money` has no caller outside this file's tests.

## Surfaces

| Surface | Role |
|---|---|
| any app or route | none |

## See

- Source: [cart.rs](../../../../../crates/dowiz-core/src/cart.rs)
