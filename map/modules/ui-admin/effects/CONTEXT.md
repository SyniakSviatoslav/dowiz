# ui-admin effects: what would a change hit

One job: route a change in the console to what it reaches.

## I am changing...

| Change | Open | Hits |
|---|---|---|
| how requests, notices, caches or the session work | [console-core](../objects/console-core.md) | every screen |
| a row under "More", a tile, a tab | [staff-view](../objects/staff-view.md) | `access.js`; `access.test.mjs` |
| a screen's arithmetic (`*-logic.js`, `*-calc.js`) | the screen's row in [CONTEXT.md](../CONTEXT.md) | its test beside it; where it restates a server sum, the server is the authority (not compared in this audit) |
| the dish sheet | [ui-lib](../../ui-lib/AGENTS.md) `lib/dish-edit.js` | the menu routes; the published menu is rewritten at the next catalogue change ([published-menu](../../ui-store/objects/published-menu.md)) |
| the floor plan editor | [reservation](../../dowiz-core/objects/reservation.md) | `lib/floorplan.js`; the storefront's booking screen; the room's floor |
| words | [language-set](../../ui-lib/objects/language-set.md) | `i18n.js`, `i18n-ru.js` and each screen's `*-i18n.js` or `*-words.js`; every language needs every key |
| a route's body or answer | [route-table](../../worker-api/objects/route-table.md) | the screen that calls it: find it with `grep -rn "<path>" workers/api/public/admin` |
| the push notification | this row | `sw.js` and `lib/push-sw.js`; scope `/admin/` |
| a file another app imports | this row | 6 files of `ui-room` and 6 of `e2e` name `admin/` paths ([modules](../../../effects/modules.md)) |

## What points in from outside the tree

Owners' open tabs and installed copies; push subscriptions registered against the service worker's scope;
bookmarks to the console's address.

## Check

`python3 -I map/_tools/links.py` exits 0.
