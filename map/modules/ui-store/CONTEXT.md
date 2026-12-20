# ui-store: how to walk it

One job: name every storefront script once, by the act it belongs to. Paths are under `workers/api/public/store/`
unless they start with another folder. The entry is `workers/api/public/app.js`: it boots the three acts, wires
the modules, and decides nothing about money or order state (`workers/api/public/app.js:1-7`).

## Scripts by act

| Act | Scripts | What |
|---|---|---|
| boot and shell | `workers/api/public/app.js`, `shell.js`, `state.js`, `storage.js`, `ui.js`, `parts.js`, `nav.js`, `motion.js`, `sea.js`, `install.js`, `i18n.js`, `i18n-ru.js` | the entry; the menu read path; state and non-visual rules; safe `localStorage`; the sheet and toast; the tab bar; ambience; words |
| 1 arrive | `venue.js`, `bag.js`, `bag-core.js`, `bag-words.js`, `table.js` | the venue as a place; the welcome from a bag card's QR; ordering at a table from its QR |
| 2 choose | `menu.js`, `dish.js`, `flags.js`, `avoid.js`, `sense.js`, `sense-view.js`, `sense-ui.js`, `foryou-view.js`, `taste.js`, `taste-int.js`, `taste-device.js`, `taste-venue.js`, `taste-held.js`, `taste-words.js`, `voice-order.js` | the menu, built once and then mutated; the dish sheet; allergen filter; taste words; the guest's taste memory, scored on the phone; ordering by voice |
| basket and checkout | `cart.js`, `how.js`, `address.js`, `checkout.js`, `order-key.js`, `paydetect.js`, `consent.js`, `sms-box.js`, `eta.js` | the basket and totals; how the order reaches the customer; the delivery point on a map; checkout; the idempotency key; which wallet to offer; consent boxes; the estimate, asked of the server |
| 3 receive | `track.js`, `track-map.js`, `chat.js`, `stamps.js`, `refund-note.js`, `order-proof.js` | the order watched; the courier on a map; chat with the courier; the stamp card; a refund's note; the receipt's price certificates |
| booking | `booking.js`, `booking-mine.js`, `booking-words.js` | booking a table on the venue's floor plan; a guest's own bookings |
| price check | `verify.html`, `verify.js`, `verify.wasm` | a receipt line's price proved offline; see [price-proof](objects/price-proof.md) |

## What it keeps on the device

| Where | What | Script |
|---|---|---|
| `localStorage` through `storage.js` | language, currency, the cart, remembered contact details, install prompt state | `state.js`, `checkout.js`, `address.js`, `i18n.js`, `install.js` |
| IndexedDB | the published menu's root and objects, verified by name on every read | `workers/api/public/lib/blocks.js` through `shell.js` |
| IndexedDB | the guest's taste memory, with its own switch | `taste-device.js` |
| the service worker's cache | the shell: the document, its scripts and stylesheets; never the menu, prices or an order (`workers/api/public/sw.js:3-8`) | `workers/api/public/sw.js` |

Which keys each script writes was counted by `grep`, not read line by line.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `app.js` | `workers/api/public/app.js`, the STOREFRONT's entry, outside `store/` | `room/app.js`, `courier/app.js`, each app's own entry |
| `sw.js` | `workers/api/public/sw.js`, the storefront's | `room/sw.js`, `courier/sw.js`, `kit/sw.js` |
| `shell.js` | the menu's read path off the Worker | the service worker's `SHELL` list, the files kept for offline |
| `ui.js` | the storefront's own sheet and toast | `lib/ui/`, the shared components |
| `stamps.js`, `sense.js` | storefront views | `lib/stamps.js`, `lib/sense-words.js`, the shared rules and words |
| `table.js` | ordering at a table | `room/canvas/table.js`, the room's table sheet |
| `eta.js` | asks the server for the estimate | `workers/api/src/eta.rs`, `dowiz_core::eta`, which compute it |

## Check

`python3 -I map/_tools/links.py` exits 0. Script list: `git ls-files workers/api/public/store`.
