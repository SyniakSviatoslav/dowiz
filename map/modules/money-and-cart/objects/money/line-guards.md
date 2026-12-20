---
type: object
cluster: money
universe: leftover
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/money.rs
description: leftover - compute_line_total and assert_non_negative; no caller in the Worker
---

# Line guards

`compute_line_total` (unit price plus modifiers, times quantity, overflow-checked) and `assert_non_negative`.

## Why this shape

Unchecked `unit * quantity` used to wrap; both helpers return `Err` instead
(`crates/dowiz-core/src/money.rs:291-295`).

## Shape

- `compute_line_total`: `crates/dowiz-core/src/money.rs:296-309`
- `assert_non_negative`: `crates/dowiz-core/src/money.rs:312-317`
- facade re-export: `kernel/src/lib.rs:884`

## Connected to

- **looks-like-but-is-not:** the three sums that do price lines: `price_basket`
  (`workers/api/src/services/ordering/pricing.rs:148-149`), `Order::compute_subtotal`
  (`crates/dowiz-core/src/domain.rs:147-157`) and `Cart::price` (`crates/dowiz-core/src/cart.rs:101-123`)

## If you change this

- **Hits:** `assert_non_negative` callers in `crates/dowiz-core/src/domain.rs:221`, `catalog.rs`,
  `ports/owner_surface.rs`, `ports/payment_provider.rs`. `compute_line_total` has no caller outside its own tests
  and `bebop-lang/bench/oracles/rust/src/bin/money.rs`.
- **Does not hit:** any amount the Worker computes. The Worker's line sum is unchecked `i64`
  (`workers/api/src/services/ordering/pricing.rs:149`), bounded by quantity 1 to 99 (`:117`) and a price at or
  above zero (`:133`).

## Surfaces

| Surface | Role |
|---|---|
| kernel order code outside the Worker path | reads |
| Worker | none |

## See

- Source: [money.rs](../../../../../crates/dowiz-core/src/money.rs)
