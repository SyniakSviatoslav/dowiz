---
type: object
cluster: fx
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-hub/src/room/pay/fx.rs
description: live - a payment in another currency: the rate's unit, convert, settle
---

# Payment exchange

`dowiz_hub::room::pay::fx`: `convert`, `settle`, `Settled`, `RATE_SCALE`. Product word: paying a lek bill with
euro notes at a stated rate.

## Why this shape

`rate_ppm` is order-currency MINOR units per one payment-currency MINOR unit, times 1 000 000, so both
currencies' decimal places are inside the number and no caller scales by 100
(`crates/dowiz-hub/src/room/pay/fx.rs:9-20`). A rate on a same-currency payment is refused, because a recorded
number that means nothing gets believed later (`:67-69`).

## Shape

- `RATE_SCALE`: `crates/dowiz-hub/src/room/pay/fx.rs:38`; `Settled`: `:42-49`
- `convert`: rate at least 1, half-up in `i128`, range-checked: `:52-63`
- `settle`: unknown code refused, missing or surplus rate refused, a result under one minor unit refused: `:70-91`
- the Worker re-exports it and keeps the tests: `workers/api/src/command/pay/fx.rs:7`

## Connected to

- **owned-by:** `room::pay::decide`, its only caller (`crates/dowiz-hub/src/room/pay.rs:237`)
- **joins:** [currency](../money/currency.md), [till-money](../money/till-money.md)
- **looks-like-but-is-not:** tax `RatePpm` (capped at 1 000 000); the display rate of
  [display-rates](display-rates.md) (major units); `EscrowState::Settled`

## If you change this

- **Hits:** the payment record: `currency`, `rate_ppm`, `amount_in_order_currency`
  (`crates/dowiz-hub/src/room/pay.rs:251-259`), read back by `settles` and `paid_of` (`:124-131`), by fiscal
  documents (`workers/api/src/fiscal/document.rs`, `workers/api/src/fiscal/receipt.rs:85`) and by the room app
  (`workers/api/public/room/logic.js:115`). Payments already stored keep the old meaning.
- **Hits, by hand:** the browser twin: `ratePpm` builds the rate from typed text and `convertPpm` repeats the
  rounding (`workers/api/public/room/logic.js:91-107`); the wasm export `bw_pay`
  (`crates/dowiz-hub-wasm/src/decide_abi.rs:116`).
- **Does not hit:** storefront prices shown in another currency; that is a display reading with a different rate
  unit.

## Surfaces

| Surface | Role |
|---|---|
| staff room app (`POST /api/staff/orders/:id/pay`, `workers/api/src/services/orders/room/pay.rs:45`) | writes |
| fiscal documents, till | read |

## See

- Source: [fx.rs](../../../../../crates/dowiz-hub/src/room/pay/fx.rs)
