# ui-room: module map

One module map of the [general map](../../AGENTS.md). The room: the floor staff's app (waiter, Counter-Manager)
and the kitchen's canvas board, in `workers/api/public/room/`. The module also owns the two crates that exist to
build its committed wasm: `crates/dowiz-hub-wasm` and `crates/dowiz-canvas`. Universe: live, static assets of the
Worker. Read at commit `27694a89` on 2026-12-20: 56 files under `room/`, 130 under `crates/dowiz-hub-wasm` (96 of
them fixtures), 32 under `crates/dowiz-canvas`.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | the two surfaces (DOM room, canvas board), every script by job, the two crates |
| [objects/](objects/_index.md) | cards: the room's wire, the kitchen tablet's wasm, the canvas board's wasm |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in the room": what it hits |

Payments at the table, currency conversion, the till and tips are carded in
[money-and-cart](../money-and-cart/AGENTS.md): [payment-fx](../money-and-cart/objects/fx/payment-fx.md),
[till-money](../money-and-cart/objects/money/till-money.md),
[other-carts](../money-and-cart/objects/cart/other-carts.md).

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing how a payment is entered, converted or summed in the room | [payment-fx](../money-and-cart/objects/fx/payment-fx.md) | that card and the general map's copies table |
| changing reads, writes, the session or the offline queue | [room-wire](objects/room-wire.md) | the card's Hits |
| changing the kitchen tablet's offline stock or order taps | [kitchen-tablet](objects/kitchen-tablet.md) | the card's Hits: rebuild and commit the wasm |
| changing the kitchen board's drawing | [canvas-board](objects/canvas-board.md) | the card's Hits: rebuild and commit the wasm |
| looking for the script of a screen | [CONTEXT.md](CONTEXT.md) | its row |
