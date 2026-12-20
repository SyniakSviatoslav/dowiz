# worker-api effects: what would a change hit

One job: route a change inside the Worker to the card or generated list to open. Lists:
[routes.md](routes.md), [clusters.md](clusters.md).

## I am changing...

| Change | Open | Hits |
|---|---|---|
| a route's path or method | [route-table](../objects/route-table.md), then [routes.md](routes.md) | browser callers by string; `e2e/`; `tools/gates/body-fields.mjs` |
| a request body struct | [request-body](../objects/request-body.md) | browser senders; `tools/gates/body-fields.mjs`, `tools/gates/strict-body.sh` |
| an answer's JSON shape | the handler's cluster row in [CONTEXT.md](../CONTEXT.md) | browser readers; no gate checks answers, so grep the key under `workers/api/public` |
| `Call`, `Reply`, `Ctx`, `Env` | [route-seam](../objects/route-seam.md) | every handler, both the live and the in-memory arm |
| token claims, sessions, capabilities | [principal](../objects/principal.md) | tokens already issued; `workers/api/public/lib/session-logic.js` |
| how a venue is chosen | [place](../objects/place.md) | the tenant boundary of every route |
| the object's storage, chunking or `/fold/` routes | [venue-object](../objects/venue-object.md) | every venue's stored images |
| which requests run inside the object | [run-in-venue-object](../processes/run-in-venue-object.md) | `Kind`, its parameters, its handler arm and the route line, together |
| a file inside one cluster | [clusters.md](clusters.md), the cluster's section | the files outside the cluster that name it |
| pricing, totals, tax, exchange, tips | [money-and-cart effects](../../money-and-cart/effects/CONTEXT.md) | that module map |
| an image format | [dowiz-hub effects](../../dowiz-hub/effects/CONTEXT.md) | that module map |
| `workers/api/wrangler.toml` | the general [effects](../../../effects/CONTEXT.md) | bindings by name in `Env`; the deploy script |

## What points in from outside the tree

Not known for code. Known callers that are not in this tree's control: payment and message providers call the
webhook routes (`/api/webhooks/stripe`, `/api/webhooks/meta`, `/api/webhooks/telegram`, in
[routes.md](routes.md)); issued tokens and installed service workers in browsers call with yesterday's shapes.

## Check

`python3 -I map/_tools/consumers.py` regenerates both lists; `python3 -I map/_tools/links.py` exits 0.
