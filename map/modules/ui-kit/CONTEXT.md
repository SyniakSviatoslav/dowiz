# ui-kit: how to walk it

One job: name the kit's parts. Paths are under `workers/api/public/kit/` unless they start with another folder.
The kit's header counts 87 screens, loaded on demand from `screens/` and routed by URL hash, so the Worker never
sees the path after `#` (`workers/api/public/kit/app.js:3-9`).

## Scripts

| Script | What |
|---|---|
| `app.js` | the shell and hash router; the table of screens starts at `workers/api/public/kit/app.js:20` |
| `data.js` | the venue's real data; see [kit-data](objects/kit-data.md) |
| `basket.js`, `basket.ts` | the basket; see [kit-basket](../money-and-cart/objects/cart/kit-basket.md). Two files with the same header, 143 and 173 lines; which one a page loads was not traced beyond the imports of `basket.js` |
| `orders.js` | the orders this device placed, each with the token returned once at placement, without which `/api/order/:id` refuses (`workers/api/public/kit/orders.js:10-12`) |
| `me.js` | the customer's own record, kept on the device |
| `parts.js`, `icons.js`, `icon/` | pieces more than one screen draws; 124 icons inlined as one sprite |
| `install.js`, `sw.js`, `manifest.webmanifest` | installing the app; a service worker that never touches `/api/` and caches `/kit/` and `/lib/` responses at run time (`workers/api/public/kit/sw.js:6-9`) |
| `screens/` | 35 modules holding the screens; each header names the design frames it draws |

## The screens' content

Each screen ships with the designer's content as its fallback, kept on purpose so a screen still renders when the
API is down (`workers/api/public/kit/data.js:3-6`). A screen that has not been wired to `data.js` therefore
shows invented names and prices. Which of the 35 modules are wired was not counted.

## The gallery

`workers/api/public/ui-gallery/`: every `lib/ui` component in every state, language and theme, with invented
data and no network (`workers/api/public/ui-gallery/gallery.js:1-5`). It is the place to look at a component
change; it belongs to this module only by the tool's grouping.

## What it keeps on the device

`localStorage`: the basket, the customer's record, the placed orders with their tokens (`dowiz.kit.orders`,
`workers/api/public/kit/orders.js:26`). The service worker's cache: `/kit/` and `/lib/` responses.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| "the kit" | this customer app | `kernel/` is called the kernel; unrelated |
| `basket` | the kit's cart | `store/cart.js`, the storefront's cart: two carts, one server pricer |
| `screens/pass.js` | the entry QR screen | `room/pass.js`, the door that reads it |
| `e2e/kit-regression/` | the browser journeys for ALL apps, not the kit only | this module |
| `sw.js` | caches at run time | the four shell-list service workers checked by `tools/gates/sw-shell.sh:42-47` |

## Check

`python3 -I map/_tools/links.py` exits 0.
