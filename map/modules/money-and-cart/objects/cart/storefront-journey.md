---
type: object
cluster: cart
universe: ghost
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/storefront.rs
description: ghost - the kernel's checkout journey state machine; no caller outside its file
---

# Storefront journey

`dowiz_core::storefront`: `Journey`, `HubStatus`, `StorefrontSlug`, `FulfillmentChoice`. A step machine for a
checkout wizard in a canvas UI.

## Why this shape

The arc order is an invariant (no payment for an empty cart), and a client redirect can never mark a payment
captured (`crates/dowiz-core/src/storefront.rs:18-25`).

## Shape

- Module header and invariants F1 to F4: `crates/dowiz-core/src/storefront.rs:1-31`
- imports `Cart`, `PriceableLeaf`, `Money`, the payment provider port: `:37-43`
- the body below line 60 was not read in this audit

## Connected to

- **owns:** a [kernel-cart](kernel-cart.md)
- **looks-like-but-is-not:** `workers/api/src/storefront.rs`, the Worker module that holds the live order route

## If you change this

- **Hits:** this file's tests. The only other mention of the module is the facade re-export
  (`kernel/src/lib.rs:839`); the four type names appear in no other `.rs` file.
- **Does not hit:** the live storefront, its checkout, or `crate::storefront::` paths inside `workers/api`, which
  resolve to the Worker's own module.

## Surfaces

| Surface | Role |
|---|---|
| any app or route | none |

## See

- Source: [storefront.rs](../../../../../crates/dowiz-core/src/storefront.rs)
