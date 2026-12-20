---
type: object
cluster: money
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/money.rs
description: live (wallet only) - an integer amount tagged with its currency
---

# Money

`dowiz_core::money::Money`: an `i64` of minor units plus a `Currency`, with arithmetic that refuses to mix
currencies or overflow.

## Why this shape

Two amounts in different currencies must never be added as raw integers; carrying the currency in the type turns
that into an error (`crates/dowiz-core/src/money.rs:29-32`).

## Shape

- `struct Money { minor: i64, currency: Currency }`: `crates/dowiz-core/src/money.rs:79-82`
- `checked_add`, `checked_neg`, `checked_sub`, each `Result<Money, String>`: `crates/dowiz-core/src/money.rs:91-141`

## Connected to

- **owns:** nothing; it is a value
- **joins:** [currency](currency.md), [wallet-journal](wallet-journal.md), [order-ledger](order-ledger.md)
- **looks-like-but-is-not:** [till-money](till-money.md) (a map of piles) and `engine::money_guard::Money`

## If you change this

- **Hits:** on the deployed path only the wallet: `workers/api/src/wallet.rs:173` and `:318`,
  `workers/api/src/command/pay/wallet.rs:49`, and the journal they post into
  (`crates/dowiz-core/src/ledger_account.rs`).
- **Hits, not deployed with the Worker:** `crates/dowiz-core/src/catalog.rs`, `domain.rs`, `foodcourt.rs`,
  `ports/payment_provider.rs`, `storefront.rs`, `wallet/`; `engine/src/`; `payment-adapters/src/lib.rs`.
- **Does not hit:** an order's `subtotal`, `fee`, `tip` and `total`. Those are bare `i64` in the Worker
  (`workers/api/src/services/ordering/pricing.rs:50-53`, `workers/api/src/storefront.rs:841`) and in the kernel
  order (`crates/dowiz-core/src/domain.rs:147-157`); see [basket-pricer](../cart/basket-pricer.md).

## Surfaces

| Surface | Role |
|---|---|
| Worker wallet routes and wallet payment | write, read |
| order placement, tax, room payment | none |

## See

- Source: [money.rs](../../../../../crates/dowiz-core/src/money.rs)
