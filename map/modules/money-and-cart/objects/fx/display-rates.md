---
type: object
cluster: fx
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: workers/api/src/services/ordering/rates.rs
description: live - reference rates for showing a price in another currency; never charged
---

# Display rates

`GET /api/public/rates` and its reader in `lib/money.js`: what one unit of the venue's currency is worth, for
reading a price, never for charging it.

## Why this shape

An order is priced, charged and refunded in the venue's currency; a converted figure is a reading
(`workers/api/src/services/ordering/rates.rs:23-29`). The endpoint never fails the page: with no upstream it
answers the identity rate and `stale: true` (`:42-44`, `:63-73`).

## Shape

- route: `workers/api/src/lib.rs:367`; handler: `workers/api/src/services/ordering/rates.rs:45-117`
- upstream fetch and the one float, rounded into ppm: `:75`, `:89-94`
- the rate is target per base in MAJOR units; the browser applies the decimals difference before dividing:
  `workers/api/public/lib/money.js:40-44`
- no rate for the chosen currency means the venue's own currency is shown: `workers/api/public/lib/money.js:77-84`

## Connected to

- **joins:** [browser-money](../money/browser-money.md), [currency](../money/currency.md) (the `decimals` map,
  `workers/api/src/services/ordering/rates.rs:13-18`)
- **looks-like-but-is-not:** [payment-fx](payment-fx.md), whose rate is typed by staff, is in minor units, and
  does settle money

## If you change this

- **Hits:** `workers/api/public/lib/money.js` (`loadRates`, `convert`), `workers/api/public/store/state.js`,
  `admin/core.js`, `courier/app.js`; the probe `tools/live-proof/probes/59-currency-rates.mjs` and
  `e2e/flows/f5-cycle.mjs`.
- **Hits, by hand:** the currency list at `workers/api/src/services/ordering/rates.rs:88`, which does not read `Currency::EVERY`.
- **Does not hit:** any stored amount or any payment.

## Surfaces

| Surface | Role |
|---|---|
| storefront, owner console, courier app | read |
| `open.er-api.com` | upstream, outside the tree |

## See

- Source: [rates.rs](../../../../../workers/api/src/services/ordering/rates.rs)
