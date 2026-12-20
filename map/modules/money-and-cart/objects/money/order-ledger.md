---
type: object
cluster: money
universe: leftover
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/money.rs
description: leftover - per-order Earn and Reversal legs; no caller in the Worker
---

# Order ledger

`LedgerEntry`, `EntryKind`, `ledger_append`, `ledger_sum`, `reversed_leg`, `reverse_transfer`: a per-order list of
earn legs and their exact reversals.

## Why this shape

A reversal is the negation of its earn, so a compensated order sums to zero by construction
(`crates/dowiz-core/src/money.rs:144-154`).

## Shape

- `EntryKind`, `LedgerEntry`: `crates/dowiz-core/src/money.rs:158-176`
- `reversed_leg`, `ledger_append`, `ledger_sum`, `reverse_transfer`: `crates/dowiz-core/src/money.rs:184-283`
- held on the kernel order as `Order.ledger`: `crates/dowiz-core/src/domain.rs:126`

## Connected to

- **owned-by:** the kernel `Order` (`post_earn` at `crates/dowiz-core/src/domain.rs:164`, `compensate` at `:454`)
- **looks-like-but-is-not:** [wallet-journal](wallet-journal.md) (live), and `LedgerEntry` in
  `tools/ci-truth/src/main.rs:468` (CI timings)

## If you change this

- **Hits:** `crates/dowiz-core/src/domain.rs`; `kernel/benches/money_ledger.rs`; `mesh-adapter/src/lib.rs:183`,
  the only non-test caller of `post_earn` found.
- **Does not hit:** the Worker. Its placements go through `place_order`, which starts with an empty ledger
  (`crates/dowiz-core/src/domain.rs:257`), and no file under `workers/api/src` names these functions.

## Surfaces

| Surface | Role |
|---|---|
| `mesh-adapter` | writes |
| Worker | none |

## See

- Source: [money.rs](../../../../../crates/dowiz-core/src/money.rs)
