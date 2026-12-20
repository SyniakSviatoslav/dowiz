# ui-room: how to walk it

One job: name the room's scripts and the two crates behind its wasm. Paths are under `workers/api/public/room/`
unless they start with another folder.

## Two surfaces

| Surface | Page | Drawn by |
|---|---|---|
| the room (waiter, Counter-Manager) | `index.html`, entry `app.js` | DOM, from the scripts below |
| the kitchen board and table sheet | `canvas/index.html` | one `<canvas>`, drawn by `canvas/board.wasm` through `canvas/loader.js` |

`app.js` says what is where: `logic.js` pure rules, `net.js` the wire and the outbox, `sheet.js` a round,
`menu.js` adding to it, `pay.js` payments, `till.js` and `till-view.js` the drawer, `i18n.js` the words
(`workers/api/public/room/app.js:5-7`). The room is read every 20 s while visible, and a stale answer is drawn
with its age (`workers/api/public/room/app.js:9-11`).

## Scripts

| Job | Scripts | What |
|---|---|---|
| rules | `logic.js` | capabilities, stages, actions per round, amend reasons, payment methods, parsing money, rate and conversion, what is owed (`workers/api/public/room/logic.js:5-160`) |
| wire | `net.js` | the session, reads, writes through the outbox; see [room-wire](objects/room-wire.md) |
| screens | `app.js`, `screens.js`, `parts.js`, `i18n.js`, `pass-i18n.js`, `sale-i18n.js` | the entry, top-level screens, shared pieces, words |
| a round | `sheet.js`, `menu.js`, `open.js`, `transfer.js`, `guest.js` | a round's lines and changes; adding from the menu; opening a table; moving lines or a sitting; a guest's round from the table's QR |
| money | `pay.js`, `till.js`, `till-view.js` | take a payment; the drawer |
| offline sale | `offline-sale.js`, `sell.js`, `sales-db.js` | a cash sale decided on the tablet, kept in IndexedDB |
| the door | `pass.js` | a guest shows a booking's pass; see [entry-pass](../dowiz-core/objects/entry-pass.md) |
| floor | `floor.js` | the owner's plan with live state |
| help | `voice.js`, `mcp.js` | the waiter by voice; the MCP sheet |
| canvas host | `canvas/loader.js`, `canvas/board.js`, `canvas/feed.js`, `canvas/table.js`, `canvas/chime.js`, `canvas/tablet.js` | wasm to browser; the board; the hub's reads as lines; the table sheet's host; the new-ticket chime; the tablet's local stock log and order rail |
| offline shell | `sw.js` | the room's own service worker |

## The two crates

| Crate | Builds | By | Notes |
|---|---|---|---|
| `crates/dowiz-hub-wasm` | `canvas/tablet.wasm` (feature `tablet`); `workers/api/public/store/verify.wasm` (feature `verify`) | `crates/dowiz-hub-wasm/tablet.sh:68-72`, `crates/dowiz-hub-wasm/verify.sh` | the default build is a READER of einfile images with no `dowiz-hub` in its graph (`crates/dowiz-hub-wasm/Cargo.toml:51-56`); 96 fixture files feed the reader gate `crates/dowiz-hub-wasm/gate.sh` |
| `crates/dowiz-canvas` | `canvas/board.wasm` | `crates/dowiz-canvas/build.sh:38-43` | a zero-DOM scene engine with no allocator; strings in all four languages are a compile-time match (`crates/dowiz-canvas/src/lib.rs:1-21`) |

Both wasm files are COMMITTED with a `.src` file holding the digest of their sources.
`verify.wasm` belongs to the storefront's price check ([price-proof](../ui-store/objects/price-proof.md)) but is
built here.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `canvas/table.js` | the table sheet's host on the canvas | `dowiz_hub::table`, the record store; `store/table.js` |
| `canvas/tablet.js` | the kitchen TABLET's local log | `dowiz_hub::tables`, furniture |
| `logic.js` | holds a copy of payment conversion | the hub's `room/pay/fx.rs`, the authority |
| `pass.js` | the door: a booking pass | "the pass" where the kitchen hands dishes over |
| `guest.js` | a guest's round | `lib/booking-guest.js`, a guest's booking |

## Check

`python3 -I map/_tools/links.py` exits 0.
