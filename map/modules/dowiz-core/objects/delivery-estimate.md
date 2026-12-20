---
type: object
cluster: dowiz-core
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-core/src/eta.rs
description: live - the delivery estimate in integer minutes: preparation, the queue ahead, the journey
---

# Delivery estimate

The estimate: how long an order will take, built from the basket, the kitchen's queue and the distance.

## Why this shape

One published string per venue was the same for a coffee nearby and a banquet across town. The estimate is three
terms: the slowest dish plus a cost per extra portion, the remaining prep of orders ahead spread over stations,
and the journey with its handovers (`crates/dowiz-core/src/eta.rs:8-14`). Integer minutes, no float, no clock,
every step checked; it measures the kitchen, never people (`crates/dowiz-core/src/eta.rs:18-29`).

## Shape

- `BasketItem`, `QueuedOrder`, `KitchenProfile`, `Estimate`, `EtaError`: `crates/dowiz-core/src/eta.rs:37`, `:47`,
  `:55`, `:93`, `:114`
- `prep_minutes`, `queue_minutes`, `travel_minutes`: `crates/dowiz-core/src/eta.rs:150`, `:189`, `:206`
- `estimate`, `estimate_pickup`, `straight_line_m`: `crates/dowiz-core/src/eta.rs:219`, `:260`, `:294`

## Connected to

- **owned by, as a transport:** `workers/api/src/eta.rs` (the route, `workers/api/src/lib.rs:363`),
  `workers/api/src/live_eta.rs`, `workers/api/src/owner.rs`
- **joins:** each dish's `cooking_min` in the catalogue
  ([catalog-image](../../dowiz-hub/objects/catalog-image.md)); the venue's kitchen settings

## If you change this

- **Hits:** the three Worker files above; the storefront and the kit show the number
  ([consumers](../effects/consumers.md), row `eta`: `ui-store` 1, `ui-kit` 1). The courier's live position feeds
  `live_eta.rs`, not this module.
- **Does not hit:** the delivery FEE, which is priced from distance elsewhere
  ([delivery-fee](../../money-and-cart/objects/prices/delivery-fee.md)).

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | computes and serves it |
| `ui-store`, `ui-kit` | show it |

## See

- Source: [eta.rs](../../../../crates/dowiz-core/src/eta.rs)
