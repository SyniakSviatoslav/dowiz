# e2e effects: which journey drives what you are changing

One job: from a change in an app to the journey that will meet it.

## I am changing...

| Change | Journey | Note |
|---|---|---|
| the storefront's menu, cart, checkout, status page | `e2e/flows/f1-customer.mjs`, `f5-cycle.mjs` | at 390 by 844 |
| the console's sign-in, order board, dish sheet | `e2e/flows/f2-owner.mjs`, `f9-owner.mjs` | |
| the courier app's screens or element ids | `e2e/flows/f3-courier.mjs`, `f7-couriers.mjs` | the ids are a contract ([ui-courier](../../ui-courier/CONTEXT.md)) |
| the room: floor plan, till, a round | `e2e/flows/f8-room.mjs` | |
| the kitchen's offline order rail | `e2e/flows/f12-offline-kitchen.mjs` | [kitchen-tablet](../../ui-room/objects/kitchen-tablet.md) |
| stock screens | `e2e/flows/f11-stock.mjs` | |
| a CSP header, a stylesheet, a page's width | `e2e/kit-regression/render.mjs`, `mobile.mjs`, `surface-sweep.mjs` | a real browser; a 200 does not show these |
| the outbox, the service workers | `e2e/kit-regression/outbox.mjs`, `pwa.mjs`, `courier-cold.mjs` | |
| the published menu read path | `e2e/kit-regression/storefront-r2.mjs`, `storefront-replica.mjs` | [published-menu](../../ui-store/objects/published-menu.md) |
| owner create, read, update, delete routes | `e2e/kit-regression/_probe_crud.mjs` | run by the deploy's verify step |
| money totals across a venue | `e2e/gates/conservation.mjs` | a live audit; its proof runs in the gate table |
| a flow, the runner, the venue refusal | [flow-run](../objects/flow-run.md) | every deploy |

Which flow drives which screen was read from each flow's header and file name, not by running them.

## What points in from outside the tree

The QA venue's data on the deployed Worker; a credentials file on the box; a browser installed on the box or the
CI runner.

## Check

`python3 -I map/_tools/links.py` exits 0.
