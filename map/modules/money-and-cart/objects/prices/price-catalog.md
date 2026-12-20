---
type: object
cluster: prices
universe: leftover
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/catalog.rs
description: leftover - the kernel's trusted PriceCatalog and catalog tree; not on the Worker's path
---

# Price catalog

`dowiz_core::catalog`: `PriceCatalog`, `PriceEntry`, `PriceableLeaf`, `CatalogNode`, `resolve_line`,
`validate_tree`. Described as the single authority on what a line costs.

## Why this shape

It exists so a client cannot name its own price: with a catalog, each line's unit price is re-derived and the
caller's value overwritten (`crates/dowiz-core/src/catalog.rs:3-14`). The deployed Worker reaches the same goal
elsewhere, in [basket-pricer](../cart/basket-pricer.md).

## Shape

- `PriceEntry`, `PriceCatalog`, `unit_price(product_id, modifier_ids)`: `crates/dowiz-core/src/catalog.rs:23-79`
- `LeafId`, `PriceableLeaf`, `PriceComponent`, `CatalogNode`, `NodeBody`: `:101-192`
- `resolve_line`: `:231`; `validate_tree`: `:266`
- consumer `place_order_priced`: `crates/dowiz-core/src/domain.rs:275-309`

## Connected to

- **joins:** [money](../money/money.md), [kernel-order](../cart/kernel-order.md)
- **looks-like-but-is-not:** `dowiz_hub::catalog`, the venue catalogue image the Worker reads
  (`workers/api/src/services/ordering/basket.rs:13`); [product-price](product-price.md)

## If you change this

- **Hits:** `crates/dowiz-core/src/domain.rs`, `ports/owner_surface.rs`, `storefront.rs`, `vendor.rs`;
  `engine/src/checkout.rs`; `kernel/examples/canary_spans.rs`, `kernel/tests/span_metrics_init_wire.rs`.
- **Does not hit:** the Worker. It places through `place_order_at`, which calls `place_order`, not
  `place_order_priced` (`crates/dowiz-core/src/json_api.rs:260`), so every Worker order has
  `price_trusted: false` in the kernel's terms while its prices come from the Worker's pricer.

## Surfaces

| Surface | Role |
|---|---|
| kernel order code outside the Worker path, `engine/` | read |
| Worker | none |

## See

- Source: [catalog.rs](../../../../../crates/dowiz-core/src/catalog.rs)
