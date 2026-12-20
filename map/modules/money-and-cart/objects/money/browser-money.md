---
type: object
cluster: money
universe: live
status: verified
verified: 2026-12-20 @ 7236a697
entity: workers/api/public/lib/money.js
description: live - the one JS formatter and display converter, fed by the generated vocabulary
---

# Browser money

`lib/money.js`: `format`, `convert`, `formatter`, `loadRates`, `decimalsOf`, used by every browser app the Worker
serves.

## Why this shape

The rule existed three times and two copies were wrong (`workers/api/public/lib/money.js:3-9`). Decimals come
from the kernel through a generated file, so the browser cannot disagree with `Currency::minor_units`.

## Shape

- `decimalsOf` reads `DECIMALS`, falling back to 2 for an unknown code: `workers/api/public/lib/money.js:20-22`
- `convert(amount, ppm, from, to)`: `:30-45`; `format(amount, code, locale)`: `:52-67`
- `formatter({ base, display, rates, locale })`; no rate means the venue's currency: `:74-86`
- `CURRENCIES`, `DECIMALS`: generated, `workers/api/public/lib/vocab.js:93-98`
- a `money.ts` sits beside `money.js`; which one is the edited source was not established

## Connected to

- **joins:** [currency](currency.md), [display-rates](../fx/display-rates.md)
- **looks-like-but-is-not:** `cart::format_money` in Rust ([kernel-cart](../cart/kernel-cart.md)), which nothing calls

## If you change this

- **Hits:** the 32 importing files listed under `browser-money` in
  [consumers.md](../../effects/consumers.md): storefront, kit, owner console, courier app, staff room app, and
  four service workers that precache it.
- **Hits, by hand:** fallback branches that still divide by 100 and print `$` when no currency is known:
  `workers/api/public/kit/screens/cart.js:75`, `workers/api/public/kit/screens/filter.js:56`,
  `workers/api/public/kit/screens/restaurant-menu.js:53`, `workers/api/public/kit/screens/item-details.js:92`.
- **Does not hit:** amounts sent to the server; the formatter's output is never parsed back
  (`workers/api/public/store/state.js:123-126`).

## Surfaces

| Surface | Role |
|---|---|
| storefront, kit, owner console, courier, room | read |

## See

- Source: [money.js](../../../../../workers/api/public/lib/money.js)
