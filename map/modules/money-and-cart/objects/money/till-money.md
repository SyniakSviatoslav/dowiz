---
type: object
cluster: money
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: workers/api/src/command/till.rs
description: live - the cash drawer's piles, one integer per currency
---

# Till money

`command::till::Money`: a `BTreeMap<String, i64>` from currency code to minor units, the content of a cash drawer.

## Why this shape

A drawer holds lek and euro notes as separate piles; the drawer is counted in the currency paid, the bill in the
order's currency (`crates/dowiz-hub/src/room/pay/fx.rs:3-7`).

## Shape

- `pub type Money = BTreeMap<String, i64>`: `workers/api/src/command/till.rs:46`
- `currency_ok` checks a code against the kernel's set: `workers/api/src/command/till.rs:147-148`
- the fold over a period (`float`, `pay_in`, `pay_out`, `counted`, `over_short`, `expected`):
  `workers/api/src/command/till/fold.rs:17-51`, `:174-199`

## Connected to

- **joins:** [currency](currency.md); recorded payments from [payment-fx](../fx/payment-fx.md)
- **looks-like-but-is-not:** [money](money.md), the kernel struct of the same name

## If you change this

- **Hits:** `workers/api/src/command/till/fold.rs`, `workers/api/src/services/orders/offline_sale/rules.rs` and
  `sync.rs`, the room till tests.
- **Does not hit:** the bill's arithmetic; "paid" is summed in the order's currency by `paid_of`
  (`crates/dowiz-hub/src/room/pay.rs:131`).

## Surfaces

| Surface | Role |
|---|---|
| staff room app, through the till routes | writes, reads |

## See

- Source: [till.rs](../../../../../workers/api/src/command/till.rs)
