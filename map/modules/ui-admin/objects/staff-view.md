---
type: object
cluster: ui-admin
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/admin/access.js
description: live - which console tabs, rows and tiles a member of staff is shown, by capability word; the hub still decides
---

# Staff view

The staff view: the console's filter that hides from a member of staff what the hub would refuse them.

## Why this shape

The kitchen reaches most of the console except money, revenue, customers' personal data, staff admin, legal, data
safety, keys and tax. The hub decides: every route asks its own door, and this file only avoids drawing a row
that would answer 403; an owner sees everything (`workers/api/public/admin/access.js:1-8`).

## Shape

- capability words: `advance`, `catalog`, `stock` open a KITCHEN row (`workers/api/public/admin/access.js:17`);
  tabs by word in `TAB_CAPS`: `take_orders`, `advance`, `catalog`, `stock`
  (`workers/api/public/admin/kitchen-logic.js:17-22`)
- `SECTION_CAPS`: one entry per row under "More" (`workers/api/public/admin/access.js:24-35`)
- `READ_ONLY`: rows staff may open but not change (`workers/api/public/admin/access.js:38`)
- `TILE_CAPS`, `canOpen`, `canTile`, `readOnly`, `sectionsFor`, `tilesFor`, `tabsFor`, `lessonsFor`
  (`workers/api/public/admin/access.js:41-75`)
- every row of `more.js` GROUPS and every tile of `wire.js` TILES has a line here, and `access.test.mjs` fails on
  a new row without one (`workers/api/public/admin/access.js:10-11`)

## Connected to

- **joins:** [principal](../../worker-api/objects/principal.md), whose `caps` these words are; the server's
  doors in `workers/api/src/services/identity/staff/access.rs`; `crates/dowiz-hub/src/caps.rs`, where the words
  are defined
- **a second copy of:** the capability words, also matched in the room app's `logic.js`

## If you change this

- **Hits:** a row added to "More" without a line here fails `access.test.mjs`. A capability word renamed on the
  server hides rows silently for staff: the filter finds no match and draws nothing. Loosening a line here grants
  nothing: the route still refuses.
- **Does not hit:** what the owner sees; what any route allows.

## Surfaces

| Surface | Role |
|---|---|
| `ui-admin` | tabs, "More" rows, tiles, lessons |
| `worker-api` | the authority |

## See

- Source: [access.js](../../../../workers/api/public/admin/access.js)
