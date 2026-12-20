---
type: object
cluster: cart
universe: leftover
status: verified
verified: 2026-12-20 @ 7236a697
entity: engine/src/checkout.rs
description: leftover and ghost - CheckoutCart in the engine, CartSnapshot in the wallet draft
---

# Other carts

Two more types called a cart, neither linked by the Worker: `engine::checkout::CheckoutCart` (leftover) and
`wallet::draft::CartSnapshot` with its own `CartLine` (ghost).

## Why this shape

Each was written for a surface of its own: the engine's canvas checkout, and an off-device order draft.

## Shape

- `CheckoutCart`: typed lines of menu item and quantity, `total()` through `vendor::cart_total`, `place_order`
  into the kernel: `engine/src/checkout.rs:12-17`, `:49`, `:91-110`
- `CartSnapshot` and `CartLine`: `crates/dowiz-core/src/wallet/draft.rs:37-44`

## Connected to

- **joins:** [kernel-order](kernel-order.md) (`engine/src/checkout.rs:110` calls `domain::place_order`)
- **looks-like-but-is-not:** [kernel-cart](kernel-cart.md), whose `lines()` doc mentions `CartSnapshot`
  (`crates/dowiz-core/src/cart.rs:92-93`) without any code converting one into the other

## If you change this

- **Hits:** `CheckoutCart`: `engine/src/checkout.rs` only. `CartSnapshot`: `crates/dowiz-core/src/wallet/draft.rs`
  only; grep finds no use outside `crates/dowiz-core/src/wallet/` except that doc comment.
- **Does not hit:** anything the Worker serves.

## Surfaces

| Surface | Role |
|---|---|
| `engine/` (and `apps/courier/`, which depends on it) | reads, writes `CheckoutCart` |
| Worker | none |

## See

- Source: [checkout.rs](../../../../../engine/src/checkout.rs)
