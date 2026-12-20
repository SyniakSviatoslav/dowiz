# processes: how money moves

One job: one card per movement that runs on the deployed Worker.

| Process | Movement |
|---|---|
| [place-order](place-order.md) | a cart becomes priced lines, a fee, a tip, a taxed total |
| [take-payment](take-payment.md) | a payment, possibly in another currency, is settled against that total |

Not mapped: refunds (`workers/api/src/command/refund/`), wallet top-up (`workers/api/src/wallet.rs`), till open
and close (`workers/api/src/command/till.rs`), card payments (`workers/api/src/stripe/`). None was walked in this
audit.

## Check

Every step cites `path:line`, and `consumes:` / `produces:` resolve under `python3 -I map/_tools/links.py`.
