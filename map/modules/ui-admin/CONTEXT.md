# ui-admin: how to walk it

One job: find a console screen's files. Paths are under `workers/api/public/admin/`. The shell is `app.js`:
sign-in, five tabs (orders, menu, stock, couriers, more), one screen at a time, every action a sheet; the console
is a view over server state and decides nothing about an order's life
(`workers/api/public/admin/app.js:1-8`).

## How a screen's files are named

A screen `x` is usually up to four files: `x.js` (the DOM half), `x-logic.js` (pure rules, tested),
`x-view.js` (pure drawing), `x-i18n.js` or `x-words.js` (its words, merged into the console's dictionary). Tests
are `*.test.mjs` beside them; `dom_test.harness.mjs` runs the console in node.

## Screens by tab

| Tab or area | Scripts (prefixes) | What |
|---|---|---|
| shell | `app`, `core`, `parts`, `signin`, `theme`, `fold`, `sync`, `sync-logic`, `fresh-logic`, `i18n`, `i18n-ru`, `ux-*`, `outcome-i18n`, `sw` | see [console-core](objects/console-core.md) |
| orders | `orders`, `refund`, `aggregator`, `history`, `exceptions`, `threads`, `bookings` | the queue; how an order past pending ends; an aggregator order typed in; older orders; the exception report; customer messages; the day's reservations |
| menu | `menu`, `menu-edit`, `menu-flags`, `menu-recipe-logic`, `menu-history*`, `menu-margin*`, `cat-i18n`, `crud-i18n`, `option-bom*`, `sense`, `sense-recipe-view`, `sense-builder`, `publish*`, `brand-extra` | dishes by category; claims; the recipe picker; edit history; margin; an option's recipe; taste; the Published-menu card; the look |
| stock | `stock`, `ingredients*`, `nom*`, `prep*`, `prep-list*`, `start-stock*`, `stock-storages*`, `stock-haccp`, `stock-health*`, `stock-week*`, `order-list*`, `suppliers`, `supply-resolve*`, `bulk`, `receipt-photo*`, `einvoice-logic`, `lost-sales*`, `review-i18n`, `pf2-*`, `qty-adapter` | ingredients and movements; the nomenclature; semi-finished products; the prep list; start stock; storages; raw fish records; the stock check; what to buy; suppliers; a typed name resolved to a position; bulk import; an invoice from a photo or e-invoice file; orders lost to stock-outs |
| kitchen (staff) | `kitchen*`, `kitchen-analytics`, `kitchen-topics*`, `access*`, `assistant*`, `printer`, `password` | the kitchen board inside the console; kitchen numbers; what staff may see; the agent panel; the kitchen printer; staff passwords |
| couriers | `couriers`, `zones` | who rides; the delivery area drawn by the owner |
| more: venue | `more`, `more-find`, `staff`, `floorplan`, `tableqr`, `tax`, `fiscal`, `fiscal-tip`, `ebills*`, `dpa`, `safety`, `mcp`, `wire*`, `assist-sources` | the list of everything else and its search; staff; the floor plan editor; table QR codes; tax; fiscal sending; the till link and tab; the data agreement; data and safety; agents; tiles for capabilities that had no screen |
| more: money | `analytics*`, `finance*`, `payroll*`, `offline*` | the owner's numbers; taxes and spending by hand; payroll; cash sales taken offline by a room tablet |
| more: guests | `customers`, `wallet`, `campaigns`, `stamps`, `bag*`, `taste`, `sms*`, `telegram*`, `invite-send*`, `apple-*` | the customer card; a wallet; campaigns; the stamp card; the bag insert; a guest's taste; SMS; Telegram; invites; the Apple pass's words |
| more: health | `counters-health*`, `sheaf-health*`, `snn*`, `ai*`, `voice`, `voice-plan` | the object's counters; consistency radius; the shadow section; the owner's AI; the owner by voice |

Grouping by tab was read from file headers and names, not from `more.js` GROUPS line by line; a file may be
reached from a different tab than its row says.

## Routes it calls most

Counted by script files naming the prefix: `/api/owner/stock` 18, `/api/owner/analytics` 10, `/api/owner/supplies`
9, then `/api/owner/campaigns`, `health`, `backup`, `products`, `preps` 4 each; it also calls `/api/staff/...`
(claim, password, kitchen, orders, login, refresh), `/api/auth/login`, `/api/voice`, `/api/mcp`,
`/api/print/poll`. The full route list is the Worker's [routes](../worker-api/effects/routes.md).

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `kitchen.js` | the kitchen board inside the console (DOM) | `room/canvas/`, the kitchen board on canvas |
| `sw.js` | exists only for Web Push; caches nothing (`workers/api/public/admin/sw.js:1-5`) | the storefront's and the room's service workers, which keep a shell |
| `offline.js` | lists a room tablet's offline sales | nothing in the console works offline |
| `wire.js`, `wire-*` | tiles for backend capabilities that had no screen | `room/net.js`, the room's wire |
| `sense.js`, `taste.js`, `stamps.js`, `bag.js`, `menu.js`, `voice.js` | the owner's side | files of the same name in `store/`, `room/`, `lib/` |
| `fold.js` | one collapsed section remembered per device | `workers/api/src/fold.rs`, folding events |
| `ebills*` | the till link to an outside fiscal service | `fiscal.js`, sending orders to it |

## Check

`python3 -I map/_tools/links.py` exits 0. Script list: `git ls-files workers/api/public/admin`.
