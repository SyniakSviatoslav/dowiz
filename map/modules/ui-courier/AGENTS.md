# ui-courier: module map

One module map of the [general map](../../AGENTS.md). The courier's app, in `workers/api/public/courier/`.
Universe: live, static assets of the Worker. Read at commit `27694a89` on 2026-12-20: 11 files; `app.js` is 1,307
lines and holds state, network and wiring.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | the five scripts, the routes called, what is kept on the phone |
| [objects/](objects/_index.md) | card: the courier's tap |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in the courier app": what it hits |

Money shown to a courier is formatted by [browser-money](../money-and-cart/objects/money/browser-money.md); the
cash handover's server side was not walked in this audit.

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing accept, pickup, delivered, or any tap that writes | [courier-tap](objects/courier-tap.md) | the card's Hits |
| changing a screen's markup or an element id | [CONTEXT.md](CONTEXT.md), the `screens.js` row | the ids are a contract with `e2e` |
| changing the offline shell | [effects/CONTEXT.md](effects/CONTEXT.md), the shell row | the gate it names |
