---
type: process
status: verified
verified: 2026-12-20 @ 7236a697
consumes: [../objects/cart/kernel-order.md, ../objects/fx/payment-fx.md, ../objects/money/currency.md]
produces: [../objects/money/till-money.md, ../objects/money/wallet-journal.md]
---

# take-payment

Staff record a payment against an order; it is converted into the order's currency and summed against the total.

## Input, movement, output

Input: an amount, a method, optionally a currency with its rate, optionally a tip. Movement: the hub resolves
the currency, converts, refuses an over-payment, appends a payment to the order. Output: a `payments[]` entry,
and `payment_status: "paid"` when the sum reaches the total.

## Why this shape

The bill is always counted in the order's currency and the drawer in the currency handed over
(`crates/dowiz-hub/src/room/pay/fx.rs:3-7`), so one payment carries both figures and neither is derived later.

## Steps

1. The room app turns the typed rate into `rate_ppm` and sends it with the currency:
   `workers/api/public/room/pay.js:112-115`, `workers/api/public/room/logic.js:91-102`.
2. The route passes the body on: `workers/api/src/services/orders/room/pay.rs:45`, `:97`; the Worker's `decide`
   is an adapter over the hub's: `workers/api/src/command/pay.rs:29-36`.
3. The order's currency is its own or the venue's; `fx::settle` resolves the payment:
   `crates/dowiz-hub/src/room/pay.rs:236-237`.
4. A tip raises the total; the sum paid, card rail included, may not exceed it:
   `crates/dowiz-hub/src/room/pay.rs:238-242`, `:146-152`.
5. The payment is recorded with `currency`, and with `rate_ppm` and `amount_in_order_currency` when foreign:
   `crates/dowiz-hub/src/room/pay.rs:251-259`.
6. When paid equals total the order is marked paid: `crates/dowiz-hub/src/room/pay.rs:274-275`.
7. A wallet payment also debits the journal: `workers/api/src/command/pay/wallet.rs:48-49`. Cash is counted by
   the till fold in the currency paid: `workers/api/src/command/till/fold.rs:174-183`.

## If you change this

- **Hits:** `settles` and `paid_of`, which every later sum reads (`crates/dowiz-hub/src/room/pay.rs:124-131`);
  the room app's copies (`workers/api/public/room/logic.js:104-115`); fiscal documents that print the rate
  (`workers/api/src/fiscal/receipt.rs:85`).
- **Does not hit:** the order's lines, subtotal or discount; a payment may move only `tip` and `total`
  (`crates/dowiz-hub/src/room/pay.rs:245-246`).

## See

- Source: [pay.rs](../../../../crates/dowiz-hub/src/room/pay.rs), [fx.rs](../../../../crates/dowiz-hub/src/room/pay/fx.rs)
