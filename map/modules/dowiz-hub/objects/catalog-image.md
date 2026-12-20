---
type: object
cluster: dowiz-hub
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-hub/src/catalog.rs
description: live - `Catalog`, the venue and its menu (products, categories, supplies, promos) in one KV image
---

# Catalogue image

`Catalog`: the venue's own record and its menu, in an einfile KV store; in product words, "the menu".

## Why this shape

The menu is read on every storefront load and written rarely, so it is one small keyed image with a projection read
out of it (`Projection`, `crates/dowiz-hub/src/catalog.rs:32`), not a log.

## Shape

- `pub struct Catalog { kv: KvImage, .. }`: `crates/dowiz-hub/src/catalog.rs:58`
- `create`, `load`, `to_bytes`, `compact`, `projected`, `root`, `usage` (`crates/dowiz-hub/src/catalog.rs:77`,
  `:81`, `:107`, `:113`, `:129`, `:142`, `:73`)
- the venue: `set_location`, `location` (`crates/dowiz-hub/src/catalog.rs:146`, `:150`)
- products and categories: `set_product`, `product`, `products`, `remove_product`, `set_category`, `categories`,
  `remove_category` (`crates/dowiz-hub/src/catalog.rs:154`, `:158`, `:170`, `:222`, `:164`, `:230`, `:226`)
- supplies: `set_supply`, `supply`, `supplies`, `remove_supply` (`crates/dowiz-hub/src/catalog.rs:174`, `:178`,
  `:184`, `:211`)
- promo codes: `set_promo`, `promo`, `promos`, `remove_promo` (`crates/dowiz-hub/src/catalog.rs:188`, `:192`,
  `:198`, `:204`)
- every value is a JSON string the caller built; the crate does not hold a product struct
- ceiling: `DEFAULT_CATALOG_BYTES = CEILING_BYTES` (`crates/dowiz-hub/src/catalog.rs:41`)

## Connected to

- **joins:** `modifiers` (what may be changed on a dish, and its price: see
  [product-price](../../money-and-cart/objects/prices/product-price.md)), `allergens`, `sense`, `import`, `promo`
- **looks like but is not:** `PriceCatalog` in `dowiz-core`
  ([price-catalog](../../money-and-cart/objects/prices/price-catalog.md)), which has no deployed caller

## If you change this

- **Hits:** the JSON inside each value is shaped by the Worker's writers and read by its pricer and by the
  storefront's menu route; 74 files of `worker-api` name `dowiz_hub::catalog`
  ([consumers](../effects/consumers.md), row `catalog`). A key or value change is a stored-format change for every
  venue's menu, and the menu's edit journal (`workers/api/src/catalog_history.rs`) restores from old writes.
- **Does not hit:** stock levels and recipes: those are `stock` and `prep`, other images.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | reads and writes; 10 non-test files call `Catalog::load` |
| `ui-store`, `ui-admin`, `ui-room` | see the menu only as the JSON a route answers |

## See

- Source: [catalog.rs](../../../../crates/dowiz-hub/src/catalog.rs)
