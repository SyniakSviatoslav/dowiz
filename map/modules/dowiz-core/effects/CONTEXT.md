# dowiz-core effects: what would a change hit

One job: route a change in `crates/dowiz-core` to the card or list to open. File lists are generated:
[consumers.md](consumers.md).

## I am changing...

| Change | Open | Hits outside the crate |
|---|---|---|
| order statuses or transitions | [order-status](../objects/order-status.md) | `lib/vocab.js` (generated), words and colours per app, stored orders |
| placing an order, the order's JSON | [kernel-order](../../money-and-cart/objects/cart/kernel-order.md) | every stored order; the Worker's order commands |
| money, currency, scale | [money-and-cart effects](../../money-and-cart/effects/CONTEXT.md) | that module map; the general map's copies table |
| tax | [tax-law](../../money-and-cart/objects/money/tax-law.md) | 16 Worker files, 4 hub files |
| the journal | [wallet-journal](../../money-and-cart/objects/money/wallet-journal.md) | 10 Worker files |
| bookings | [reservation](../objects/reservation.md), [entry-pass](../objects/entry-pass.md) | the Worker's `booking` cluster; passes already issued |
| threads | [thread](../objects/thread.md) | `workers/api/src/social.rs` and two files beside it |
| the estimate | [delivery-estimate](../objects/delivery-estimate.md) | three Worker files |
| fulfilment kinds | [vocab](../../ui-lib/objects/vocab.md) | `lib/vocab.js` (generated); `workers/api/src/services/ordering/fulfilment.rs` |
| anything under `pq/` | [pq-primitives](../objects/pq-primitives.md) | sealed backups, signed roots, `tools/gates/pq-words.sh` |
| any other module | [consumers.md](consumers.md), its row | usually `kernel` only; then leftover crates |
| a module's name, or moving one | [consumers.md](consumers.md) | `kernel/src/lib.rs` re-exports the crate; shims under `kernel/src/` keep old paths |
| a `pub mod` line added or removed | rerun the tool | the generated list |

## Three things that change with any edit here

- `kernel` re-exports this crate, one `pub use dowiz_core::...` line per module from `kernel/src/lib.rs:22` on, so a renamed item breaks `dowiz_kernel::` paths in the
  Worker even where no file says `dowiz_core`.
- `tools/gen-vocab` links this crate; `tools/gates/vocab.sh` compares its output with the committed
  `workers/api/public/lib/vocab.js`.
- The crate is `no_std` with zero dependencies (`crates/dowiz-core/src/lib.rs:17`); a new dependency or a `std`
  call breaks that for every embedder.

## What points in from outside the tree

Not known. Whether another repository depends on this crate by path or git was not checked.

## Check

`python3 -I map/_tools/consumers.py` regenerates the list; `python3 -I map/_tools/links.py` exits 0.
