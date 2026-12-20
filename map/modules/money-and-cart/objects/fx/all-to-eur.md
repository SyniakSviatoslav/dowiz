---
type: object
cluster: fx
universe: ghost
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/money.rs
description: ghost - convert_all_to_eur_cents; no caller
---

# Lek to euro cents

`money::convert_all_to_eur_cents(amount_all, rate_ppm)`: a display conversion from whole lek to euro cents.

## Why this shape

A port of an old TypeScript formatter (`crates/dowiz-core/src/money.rs:319-327`). Its rate is euro per lek in
MAJOR units, and the function multiplies by 100 itself to reach cents.

## Shape

- the function: `crates/dowiz-core/src/money.rs:328-338`
- facade re-export: `kernel/src/lib.rs:884`

## Connected to

- **looks-like-but-is-not:** [payment-fx](payment-fx.md) `convert`, whose rate already contains the decimal
  places; passing one function's rate to the other is wrong by a factor of 100

## If you change this

- **Hits:** its own tests in `money.rs`. Grep for the name finds only `crates/dowiz-core/src/money.rs` and the
  re-export; documentation and `bebop-lang` text mention it without calling it.
- **Does not hit:** any conversion that runs. Display conversion is `lib/money.js`; payment conversion is `fx`.

## Surfaces

| Surface | Role |
|---|---|
| any app or route | none |

## See

- Source: [money.rs](../../../../../crates/dowiz-core/src/money.rs)
