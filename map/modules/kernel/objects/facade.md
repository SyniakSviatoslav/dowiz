---
type: object
cluster: kernel
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: kernel/src/lib.rs
description: live - the `dowiz_kernel::` paths the Worker imports: eight re-exports of dowiz-core modules
---

# Facade

The facade: `dowiz_kernel::<module>` paths that resolve to `dowiz_core::<module>`.

## Why this shape

The core was extracted into a `no_std` crate; the old crate stayed as a facade so existing `dowiz_kernel::` and
`crate::` paths keep working (`crates/dowiz-core/src/lib.rs:14-16`). The Worker's own header still says every
order decision is made by `dowiz_kernel::json_api` (`workers/api/src/lib.rs:3`).

## Shape

What `workers/api/src` imports through it, with the count of mentions:

| Path | Mentions | Resolves to | Card |
|---|---|---|---|
| `dowiz_kernel::reservation` | 14 | shim `kernel/src/reservation.rs` | [reservation](../../dowiz-core/objects/reservation.md) |
| `dowiz_kernel::ledger_account` | 14 | shim `kernel/src/ledger_account.rs` | [wallet-journal](../../money-and-cart/objects/money/wallet-journal.md) |
| `dowiz_kernel::json_api` | 7 | `kernel/src/lib.rs:829` | [kernel-order](../../money-and-cart/objects/cart/kernel-order.md) |
| `dowiz_kernel::eta` | 7 | shim `kernel/src/eta.rs` | [delivery-estimate](../../dowiz-core/objects/delivery-estimate.md) |
| `dowiz_kernel::money` | 6 | shim `kernel/src/money.rs` | [money](../../money-and-cart/objects/money/money.md) |
| `dowiz_kernel::thread` | 5 | shim `kernel/src/thread.rs` | [thread](../../dowiz-core/objects/thread.md) |
| `dowiz_kernel::order_machine` | 5 | `kernel/src/lib.rs:428` | [order-status](../../dowiz-core/objects/order-status.md) |
| `dowiz_kernel::pass` | 3 | shim `kernel/src/pass.rs` | [entry-pass](../../dowiz-core/objects/entry-pass.md) |

The Worker enables one feature: `json-api` (`workers/api/Cargo.toml:29`), which turns on `dowiz-core/json-api`
(`kernel/Cargo.toml:31`).

## Connected to

- **owned by:** `dowiz-core`, which holds the code
- **looks like but is not:** an API of its own: the facade adds no behaviour to these eight

## If you change this

- **Hits:** removing or renaming a re-export or a shim breaks the Worker's imports at compile time. Changing the
  `json-api` feature's contents changes what the Worker links. `tools/gen-vocab` and the leftover crates listed in
  [CONTEXT.md](../CONTEXT.md) also compile against the facade.
- **Does not hit:** behaviour: to change what one of the eight DOES, edit `crates/dowiz-core` and follow that
  module's card.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | imports the eight paths |

## See

- Source: [lib.rs](../../../../kernel/src/lib.rs)
