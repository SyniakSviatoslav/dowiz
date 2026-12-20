---
type: object
cluster: money
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/tax.rs
description: live - tax rate in parts per million, tax of an amount, the order summary
---

# Tax law

`dowiz_core::tax`: `RatePpm`, `tax_of` and `summarise`, also reachable as `money::tax_of` through a re-export.

## Why this shape

One integer rate type, refused above 100 % where it is parsed, so no decimal rate reaches arithmetic
(`crates/dowiz-core/src/money.rs:285-289`). The summary is the only place an order's taxed total is computed.

## Shape

- `RatePpm(u32)`, `MAX = 1_000_000`, `parse`: `crates/dowiz-core/src/tax.rs:47-82`
- `tax_of(base, rate, inclusive)`: `crates/dowiz-core/src/tax.rs:92`
- `TaxLine`, `TaxGroup`, `TaxInput`, `TaxSummary`, `summarise`: `crates/dowiz-core/src/tax.rs:105-157`
- re-export into `money`: `crates/dowiz-core/src/money.rs:27`

## Connected to

- **joins:** [basket-pricer](../cart/basket-pricer.md) (each line's own `vat_ppm`), the placement process
- **looks-like-but-is-not:** the payment `rate_ppm` of [payment-fx](../fx/payment-fx.md), which may exceed
  1 000 000 and so cannot be a `RatePpm` (`crates/dowiz-hub/src/room/pay/fx.rs:22-24`)

## If you change this

- **Hits:** the stamp that writes `envelope["tax"]` and the final `total`
  (`workers/api/src/services/ordering/tax_block.rs:49`, `:75-76`); the fiscal body
  (`workers/api/src/fiscal/ebills_body/adjust.rs:84`); the per-dish rate reader
  (`workers/api/src/services/ordering/pricing.rs:170-175`); the hub's block view
  (`crates/dowiz-hub/src/block/view.rs:141-142`).
- **Hits, not deployed with the Worker:** `estimate_order_total` (`crates/dowiz-core/src/money.rs:406`),
  `compute_order_total` (`crates/dowiz-core/src/domain.rs:207-223`).
- **Does not hit:** `fx::convert`; it copies the rounding and shares no code.

## Surfaces

| Surface | Role |
|---|---|
| Worker placement, fiscal documents | read |
| hub block view | reads |

## See

- Source: [tax.rs](../../../../../crates/dowiz-core/src/tax.rs)
