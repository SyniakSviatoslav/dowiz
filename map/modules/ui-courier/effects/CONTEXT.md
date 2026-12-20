# ui-courier effects: what would a change hit

One job: route a change in the courier app to what it reaches.

## I am changing...

| Change | Open | Hits |
|---|---|---|
| a tap that writes, or the offline queue | [courier-tap](../objects/courier-tap.md) | queued taps on phones; `lib/outbox.js` |
| a screen's markup or an element id | [CONTEXT.md](../CONTEXT.md) | `app.js` binds the ids; the e2e journeys drive them; `screens.test.mjs` |
| the poll or position intervals | [CONTEXT.md](../CONTEXT.md), Timers | Worker requests per courier on shift |
| a script's imports, or adding a script | this row | the `SHELL` list in `courier/sw.js`; `tools/gates/sw-shell.sh` |
| a `/api/courier/` route | [route-table](../../worker-api/objects/route-table.md) | `app.js` |
| words | [language-set](../../ui-lib/objects/language-set.md) | `i18n.js` |
| money shown | [browser-money](../../money-and-cart/objects/money/browser-money.md) | `lib/money.js` |

## What points in from outside the tree

Couriers' installed copies, each with a stored session and possibly queued taps written by an earlier build.

## Check

`python3 -I map/_tools/links.py` exits 0.
