# ui-kit: module map

One module map of the [general map](../../AGENTS.md). The kit: a second customer app built from a design kit's
screens, in `workers/api/public/kit/`, and the living style guide in `workers/api/public/ui-gallery/`. Universe:
live in the sense that both are deployed as static assets of the Worker and the kit reads and writes real venue
data. No link to `/kit/` was found in any other app's scripts or pages, so how a customer reaches it is not
known from the tree. Read at commit `27694a89` on 2026-12-20: 174 files under `kit/` (124 icons, 35 screen
modules), 3 under `ui-gallery/`.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | the kit's scripts, its screens, the gallery, what is kept on the device |
| [objects/](objects/_index.md) | card: the kit's venue data module |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in the kit": what it hits |

The kit's basket is carded in [money-and-cart](../money-and-cart/AGENTS.md):
[kit-basket](../money-and-cart/objects/cart/kit-basket.md).

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing the kit's basket or its totals | [kit-basket](../money-and-cart/objects/cart/kit-basket.md) | that card |
| changing what the kit asks the Worker | [kit-data](objects/kit-data.md) | the card's Hits |
| changing a public storefront route | [kit-data](objects/kit-data.md) | the kit is a second reader of those routes |
| changing a `lib/ui` component and wanting to see it | [CONTEXT.md](CONTEXT.md), the gallery row | the gallery page |
