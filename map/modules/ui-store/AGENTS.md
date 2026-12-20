# ui-store: module map

One module map of the [general map](../../AGENTS.md). The storefront: the customer's app, served at a venue's
subdomain from `workers/api/public/store/`, with its entry `workers/api/public/app.js` and its service worker
`workers/api/public/sw.js`. Universe: live, static assets of the Worker, chosen by Host
(`workers/api/src/lib.rs:246`). Read at commit `27694a89` on 2026-12-20: 72 files under `store/`, 50 scripts and
15 tests.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | the three acts and every script by act; what the app keeps on the device; names that mislead |
| [objects/](objects/_index.md) | cards: the published menu read path, the price proof, the order key |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in the storefront": what it hits |

The basket, its totals and the journey to a placed order are carded in
[money-and-cart](../money-and-cart/AGENTS.md): [store-cart](../money-and-cart/objects/cart/store-cart.md),
[storefront-journey](../money-and-cart/objects/cart/storefront-journey.md),
[display-rates](../money-and-cart/objects/fx/display-rates.md).

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing prices, the basket, fees, the total shown | [store-cart](../money-and-cart/objects/cart/store-cart.md) | that card and the general map's copies table |
| changing how the menu reaches the page | [published-menu](objects/published-menu.md) | the card's Hits |
| changing the receipt's price check | [price-proof](objects/price-proof.md) | the card's Hits |
| changing how an order is sent | [order-key](objects/order-key.md) | the card's Hits |
| looking for the script of a screen | [CONTEXT.md](CONTEXT.md) | its row |
| adding a script | [effects/CONTEXT.md](effects/CONTEXT.md), the shell row | the gate it names |
