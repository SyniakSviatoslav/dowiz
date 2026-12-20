---
type: object
cluster: ui-store
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/store/shell.js
description: live - the published menu: content-addressed objects under a small manifest, read from a CDN with the Worker as fallback
---

# Published menu

The published menu: what the storefront reads instead of asking the Worker, written by the venue's object at
every catalogue change.

## Why this shape

Reading the menu must not cost a Worker request. The object writes immutable, content-addressed objects and one
small `manifest.json` with a 30 second lifetime, and rewrites only what changed
(`workers/api/src/hubdo/publish.rs:1-19`). The page fails open: any missing or wrong piece answers `null` and
the Worker's menu route is read as before (`workers/api/public/store/shell.js:11-14`). An immutable object cannot
say whether the venue is open now, so the page derives that from the hours it carries
(`workers/api/public/store/shell.js:16-22`).

## Shape

- objects, by the writer's list: the FRAGMENT (the own-language menu without the clock), the WORDS of each other
  language, the price and name blocks, the photo list, the photos, `manifest.json`
  (`workers/api/src/hubdo/publish.rs:6-11`)
- the reader: `cdnOrigin`, `fromCdn`, `fromHub`, `fetchMenuIn`, `assemble`
  (`workers/api/public/store/shell.js:44`, `:170`, `:218`, `:226`, `:106`)
- the clock put back in the browser: `schedule`, `isOpenAt`, `nextOpen`, `clockAt`
  (`workers/api/public/store/shell.js:57`, `:72`, `:76`, `:88`)
- the device copy: root and objects in IndexedDB, each verified against its name
  (`workers/api/public/store/shell.js:24-28`, `workers/api/public/lib/blocks.js`)
- `fetchMenuIn` returns the SAME object `/api/public/locations/<slug>/menu` answers
  (`workers/api/public/store/shell.js:8-9`)

## Connected to

- **owned by:** the Worker's `hubdo/publish` (writer); this script (reader)
- **joins:** [catalog-image](../../dowiz-hub/objects/catalog-image.md), the source;
  [price-proof](price-proof.md), whose root is in the same manifest
- **a second implementation of:** the open-now rule of `dowiz_hub::hours`; the header says the two are pinned to
  the same instants by `shell.test.mjs` and `workers/api/src/hubdo/menu/tests.rs`

## If you change this

- **Hits:** the fragment's shape is a wire shape with three readers: this script, the Worker's own menu route, and
  [price-proof](price-proof.md) (`pricesOf` walks `fragment.categories[].products[]`). Objects already published
  stay as written until the venue's next catalogue change. A change to the hours rule must be made in
  `crates/dowiz-hub/src/hours.rs` and here.
- **Does not hit:** what the customer pays: the price is re-derived at placement
  (`workers/api/public/store/shell.js:22`).

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | publishes |
| `ui-store` | reads |

## See

- Source: [shell.js](../../../../workers/api/public/store/shell.js), [publish.rs](../../../../workers/api/src/hubdo/publish.rs)
