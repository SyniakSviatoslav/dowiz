# ui-room effects: what would a change hit

One job: route a change in the room app or its two crates to what it reaches.

## I am changing...

| Change | Open | Hits |
|---|---|---|
| payment entry, rate parsing, conversion, what is owed (`logic.js`) | [payment-fx](../../money-and-cart/objects/fx/payment-fx.md) | the hub's `room/pay/fx.rs`: a hand-kept pair in the general map's [copies table](../../../effects/CONTEXT.md) |
| the till screens | [till-money](../../money-and-cart/objects/money/till-money.md) | `/api/staff/till` routes |
| reads, writes, session | [room-wire](../objects/room-wire.md) | every DOM screen; queued writes |
| anything under `crates/dowiz-hub-wasm/src` or the crates it links | [kitchen-tablet](../objects/kitchen-tablet.md) | `tablet.wasm` must be rebuilt and committed, or the deploy refuses; `verify.wasm` for the storefront; the reader gate and its fixtures |
| anything under `crates/dowiz-canvas` | [canvas-board](../objects/canvas-board.md) | `board.wasm` must be rebuilt and committed; four canvas gates |
| `canvas/*.js` host files | [canvas-board](../objects/canvas-board.md) | the wire budget of `tools/gates/canvas-wire.sh` |
| capability names (`open_till` and the like) | [principal](../../worker-api/objects/principal.md) | `dowiz_hub::caps`; `logic.js` |
| a script's imports | this row | the `SHELL` list in `room/sw.js`; `tools/gates/sw-shell.sh` |
| the offline cash sale | [CONTEXT.md](../CONTEXT.md), its row | sales already stored on tablets in IndexedDB (`sales-db.js`) |
| words | [language-set](../../ui-lib/objects/language-set.md) | `i18n.js`, `pass-i18n.js`, `sale-i18n.js`, and `crates/dowiz-canvas/src/lang.rs` |

## What points in from outside the tree

Tablets in venues running the previous build and holding offline data (the outbox, offline sales, the tablet's
stock log and order rail) written by it; printed table QR codes that open a guest's round.

## Check

`python3 -I map/_tools/links.py` exits 0. Digests: `sh crates/dowiz-hub-wasm/tablet.sh --digest` against
`workers/api/public/room/canvas/tablet.wasm.src` (not run in this audit: no builds were run).
