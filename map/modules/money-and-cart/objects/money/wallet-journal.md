---
type: object
cluster: money
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/ledger_account.rs
description: live - the account journal a wallet balance is replayed from
---

# Wallet journal

`dowiz_core::ledger_account`: a double-entry journal with an account dimension. A wallet balance is a replay of
it, never a stored number.

## Why this shape

Every transaction sums to zero, so money only moves between accounts, and a balance cannot disagree with its own
history (`crates/dowiz-core/src/ledger_account.rs:14-24`).

## Shape

- Module header and invariant: `crates/dowiz-core/src/ledger_account.rs:1-24`
- Every amount is a [money](money.md) value; kernel facade: `kernel/src/lib.rs:408`
- Not read line by line in this audit beyond the header; names used by the Worker are `Account`, `TxKind`,
  `top_up` (found by grep `dowiz_kernel::ledger_account`).

## Connected to

- **joins:** [money](money.md), [currency](currency.md)
- **looks-like-but-is-not:** [order-ledger](order-ledger.md), the per-order `LedgerEntry` list in `money.rs`

## If you change this

- **Hits:** `workers/api/src/wallet.rs`, `workers/api/src/command/pay/wallet.rs`,
  `workers/api/src/command/pay/legs.rs`, `workers/api/src/command/refund/wallet.rs`,
  `crates/dowiz-core/src/reservation.rs`.
- **Does not hit:** cash and card payments in the room; they write `payments[]` on the order
  (`crates/dowiz-hub/src/room/pay.rs:251-259`), not journal postings.

## Surfaces

| Surface | Role |
|---|---|
| Worker wallet top-up, spend, refund | write, read |

## See

- Source: [ledger_account.rs](../../../../../crates/dowiz-core/src/ledger_account.rs)
