# worker-api: module map

One module map of the [general map](../../AGENTS.md). `workers/api` without `public/` is the Worker `dowiz-api`
(`workers/api/wrangler.toml:3`): transport and storage for the product; the rules live in the crates it links
(`workers/api/Cargo.toml:29`, `:32`, `:36`). Universe: live. Read at commit `27694a89` on 2026-12-20: 925 tracked
files under `workers/api/src`, 269 routes.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | a request's path through the Worker; the fourteen clusters, each with its entry files; names that mislead |
| [objects/](objects/_index.md) | cards for the nouns every cluster uses: route table, route seam, venue object, place, principal, request body |
| [processes/](processes/CONTEXT.md) | one movement: a request that runs inside the venue's object |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in the Worker": what it hits |
| [effects/routes.md](effects/routes.md) | generated: every route with its `lib.rs` line and handler, by owning cluster |
| [effects/clusters.md](effects/clusters.md) | generated: each cluster's size and the files outside it that name it |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| looking for the handler of a URL | [effects/routes.md](effects/routes.md) | its line: `lib.rs:N` and the handler path |
| adding or moving a route | [route-table](objects/route-table.md) | the card's Hits |
| changing what a handler may touch (bindings, objects, KV) | [route-seam](objects/route-seam.md) | the card's Hits |
| changing who may call something | [principal](objects/principal.md) | the card's Hits |
| changing how a venue's data is loaded or saved | [venue-object](objects/venue-object.md), [place](objects/place.md) | the card's Hits |
| changing a request body | [request-body](objects/request-body.md) | the gates it names |
| working inside one area (orders, fiscal, courier...) | [CONTEXT.md](CONTEXT.md), the cluster's row | its entry files, then [effects/clusters.md](effects/clusters.md) |
| changing prices, totals, tax or exchange | [money-and-cart](../money-and-cart/AGENTS.md) | that module map |

## Not mapped here

The fourteen clusters have a row each and no cards of their own. Refunds, Stripe, the till, fiscal documents,
eBills, notifications, campaigns, booking, the courier shift and analytics were not walked: their rows give entry
files and routes only.
