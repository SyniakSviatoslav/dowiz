# ui-kit effects: what would a change hit

One job: route a change in the kit or the gallery to what it reaches.

## I am changing...

| Change | Open | Hits |
|---|---|---|
| the basket, a line, a total | [kit-basket](../../money-and-cart/objects/cart/kit-basket.md) | the server's pricer decides; baskets stored on devices |
| what the kit asks or how it reshapes an answer | [kit-data](../objects/kit-data.md) | every wired screen |
| a public venue route | [kit-data](../objects/kit-data.md) | the kit and the storefront both read it |
| a screen | [CONTEXT.md](../CONTEXT.md) | `e2e/kit-regression/render.mjs`, `interact.mjs`, `mobile.mjs`, `pwa.mjs`, `surface-sweep.mjs` name `kit/` paths |
| the service worker | [CONTEXT.md](../CONTEXT.md) | installed copies; it is exempt from the shell-list gate (`tools/gates/sw-shell.sh:43-47`) |
| the entry pass screen's words | [entry-pass](../../dowiz-core/objects/entry-pass.md) | `tools/gates/pq-words.sh` reads `kit/screens/pass.js` in its proof |
| a `lib/ui` component | [ui-components](../../ui-lib/objects/ui-components.md) | look at it in `ui-gallery/` |

## What points in from outside the tree

Installed copies of the kit and their stored baskets, orders and tokens. Where `/kit/` is linked from (a QR, a
campaign, a domain) is not in the tree.

## Check

`python3 -I map/_tools/links.py` exits 0.
