---
type: object
cluster: money
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/money.rs
description: live - the 1 000 000 scale every rate is expressed in, and its copies
---

# Money scale

`MONEY_SCALE_MICRO = 1_000_000`: the parts-per-million basis shared by tax rates, payment rates and display rates.

## Why this shape

One scale for every rate means no surface converts between scales. The value is one; its declarations are several.

## Shape

- `money::MONEY_SCALE_MICRO: i128`: `crates/dowiz-core/src/money.rs:19`
- a second constant of the same name: `crates/dowiz-core/src/constants.rs:119`
- `tax::PPM: i64`: `crates/dowiz-core/src/tax.rs:38`
- `fx::RATE_SCALE: i64`: `crates/dowiz-hub/src/room/pay/fx.rs:38`
- literal `1_000_000` in `convert_all_to_eur_cents`: `crates/dowiz-core/src/money.rs:332`
- generated JS constant: `workers/api/public/lib/vocab.js:107`; literals in `workers/api/public/lib/money.js:44`
  and `workers/api/public/room/logic.js:97`, `:105`

## Connected to

- **joins:** [tax-law](tax-law.md), [payment-fx](../fx/payment-fx.md), [display-rates](../fx/display-rates.md)

## If you change this

- **Hits:** every declaration above, by hand: only `vocab.js` is generated from the constant
  (`tools/gen-vocab/src/read.rs:132`). Stored data too: `rate_ppm` on recorded payments
  (`crates/dowiz-hub/src/room/pay.rs:257-258`) and `vat_ppm` on catalogue records
  (`workers/api/src/services/ordering/pricing.rs:170-175`) are in this scale.
- **Does not hit:** amounts. Minor units are scaled by `Currency::minor_units`, not by this constant.

## Surfaces

| Surface | Role |
|---|---|
| kernel, hub, Worker, browser | read |

## See

- Source: [money.rs](../../../../../crates/dowiz-core/src/money.rs)
