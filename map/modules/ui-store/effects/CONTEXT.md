# ui-store effects: what would a change hit

One job: route a change in the storefront to what it reaches.

## I am changing...

| Change | Open | Hits |
|---|---|---|
| basket lines, unit price, fee, tip, total shown | [store-cart](../../money-and-cart/objects/cart/store-cart.md) | the server's pricer: see the general map's [copies table](../../../effects/CONTEXT.md) |
| currency shown, rates | [display-rates](../../money-and-cart/objects/fx/display-rates.md) | `lib/money.js` |
| how the menu is fetched or assembled | [published-menu](../objects/published-menu.md) | `workers/api/src/hubdo/publish.rs`; `lib/blocks.js` |
| the open-now rule | [published-menu](../objects/published-menu.md) | `crates/dowiz-hub/src/hours.rs` |
| the receipt's QR or `verify.html` | [price-proof](../objects/price-proof.md) | printed receipts; `verify.wasm` |
| how a placement is sent or retried | [order-key](../objects/order-key.md) | duplicate orders if the body string is unstable |
| a script's imports, or adding a script | this row | the `SHELL` list in `workers/api/public/sw.js`; `tools/gates/sw-shell.sh`; the cache name must change for clients to drop the old shell |
| words | [language-set](../../ui-lib/objects/language-set.md) | every language needs every key; `i18n-ru.js` holds Russian apart |
| a script the room app imports | this row | `room/net.js` imports `store/storage.js`; 10 files of `ui-room` name `store/` paths ([modules](../../../effects/modules.md)) |
| booking screens | [reservation](../../dowiz-core/objects/reservation.md) | `lib/booking-time.js`, `lib/booking-guest.js`; the Worker's booking routes |
| tracking, chat, the courier on the map | [live-socket](../../ui-lib/objects/live-socket.md) | `/api/order/:id` routes |

## What points in from outside the tree

Customers' installed copies and open tabs; printed QR codes (table codes, bag cards, receipt certificates) whose
links and encodings were fixed at print time; search engines and shared links to `<slug>.<platform>` addresses.

## Check

`python3 -I map/_tools/links.py` exits 0.
