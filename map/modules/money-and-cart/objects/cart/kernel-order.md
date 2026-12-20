---
type: object
cluster: cart
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/domain.rs
description: live - the kernel order: items and a subtotal recomputed from them
---

# Kernel order

`domain::Order` as created by `json_api::place_order_at`: the kernel takes priced lines and owns `items` and
`subtotal`. Fee, tip, discount, tax and the final total are added by the Worker afterwards.

## Why this shape

The kernel recomputes `subtotal` and `total` from items on every fold, so a total forged in JSON cannot survive
(`crates/dowiz-core/src/json_api.rs:108-117`).

## Shape

- `Order::compute_subtotal`, checked multiply and add: `crates/dowiz-core/src/domain.rs:147-157`
- `place_order`: `total = subtotal`, `price_trusted: false`, empty ledger: `crates/dowiz-core/src/domain.rs:234-257`
- `place_order_at` and `finish_place_order`: `crates/dowiz-core/src/json_api.rs:238-266`
- every parsed line gets `currency: Currency::All`, whatever the venue trades in:
  `crates/dowiz-core/src/json_api.rs:85`

## Connected to

- **joins:** [basket-pricer](basket-pricer.md) (supplies `unit_price`), the placement process
- **looks-like-but-is-not:** `place_order_priced`, which re-derives prices from
  [price-catalog](../prices/price-catalog.md) and sets `price_trusted: true`
  (`crates/dowiz-core/src/domain.rs:275-309`); the Worker does not call it

## If you change this

- **Hits:** `workers/api/src/storefront.rs:740`, `workers/api/src/command/aggregator.rs:169`, status changes
  through `apply_event_logic` (`workers/api/src/command/advance.rs:115`, `workers/api/src/courier.rs:366`);
  outside the Worker: `mesh-adapter/src/lib.rs:129`, `engine/src/checkout.rs:110`, `kernel/src/wasm.rs:27-32`.
- **Does not hit:** the total a customer pays. That is `envelope["total"]`, written by the Worker
  (`workers/api/src/storefront.rs:849`, `workers/api/src/command/place.rs:183`) and then by the tax stamp
  (`workers/api/src/services/ordering/tax_block.rs:76`).

## Surfaces

| Surface | Role |
|---|---|
| Worker placement and status routes | write, read |

## See

- Source: [domain.rs](../../../../../crates/dowiz-core/src/domain.rs)
