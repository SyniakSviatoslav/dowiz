---
type: object
cluster: money
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/money.rs
description: live - the closed set of currencies and their decimal places
---

# Currency

The enum of currencies the product knows (`ALL`, `EUR`, `USD`) and how many decimal places each minor unit has.

## Why this shape

Lek has no minor unit and euro has two, so a bare integer means two things. The decimal count lives beside the code
so every surface reads it from one place; drawing 1500 lek as 15.00 was a real defect
(`workers/api/public/kit/data.js:57-65`).

## Shape

- `enum Currency { All, Eur, Usd }`: `crates/dowiz-core/src/money.rs:34-41`
- `EVERY`, `code`, `from_code` (unknown code is `None`): `crates/dowiz-core/src/money.rs:46-62`
- `minor_units`: ALL 0, EUR 2, USD 2: `crates/dowiz-core/src/money.rs:67-73`

## Connected to

- **owned-by:** `dowiz_core::money`, re-exported whole by `kernel/src/money.rs:7`
- **joins:** [money](money.md), [payment-fx](../fx/payment-fx.md), [browser-money](browser-money.md) through the
  generated `workers/api/public/lib/vocab.js:93-98`
- **looks-like-but-is-not:** the three hand-written copies of the set below

## If you change this

- **Hits:** adding a currency changes the generated vocabulary (`tools/gen-vocab/src/read.rs:115-118`; regenerate
  `vocab.js`), the rates endpoint's decimals map (`workers/api/src/services/ordering/rates.rs:15-16`), till and
  wallet validation (`workers/api/src/command/till.rs:147`, `workers/api/src/wallet.rs:168`), Stripe refund
  scaling (`workers/api/src/stripe/refund.rs:34`), SMS amounts (`workers/api/src/notify.rs:38`).
- **Hits, by hand:** copies that do not read `EVERY`: `["ALL", "EUR", "USD"]` in
  `workers/api/src/services/ordering/rates.rs:88`; `TILL_CURRENCIES = ['ALL', 'EUR']` in
  `workers/api/public/room/logic.js:51`; `currency: Currency::All` on every kernel order line
  (`crates/dowiz-core/src/json_api.rs:85`).
- **Does not hit:** the tax law; it takes bare integers and never sees a currency.

## Surfaces

| Surface | Role |
|---|---|
| Worker (till, wallet, pay, rates, notify, Stripe refund) | reads |
| browser apps, through `vocab.js` | read |
| `tools/gen-vocab` | reads, writes `vocab.js` |

## See

- Source: [money.rs](../../../../../crates/dowiz-core/src/money.rs)
