# dowiz-core: module map

One module map of the [general map](../../AGENTS.md). `crates/dowiz-core` is the `no_std` core: the order state
machine, money, tax, reservations, threads, estimates, passes, the post-quantum primitives, and a large body of
mathematics (`crates/dowiz-core/src/lib.rs:1-17`). Universe: live as a crate, linked by the Worker
(`workers/api/Cargo.toml:36`) and by `dowiz-hub` (`crates/dowiz-hub/Cargo.toml:28`). But of its 230 `pub mod`
lines, the deployed code names 12; the rest are reached only by `kernel` and by leftover crates.
Read at commit `27694a89` on 2026-12-20.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | the 12 modules the deployed code names, each with its callers; how the other 218 group |
| [objects/](objects/_index.md) | cards for the deployed nouns not already carded under money and cart |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in the core": what it hits |
| [effects/consumers.md](effects/consumers.md) | generated: for each `pub mod`, the files of other modules that name it |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing order statuses or transitions | [order-status](objects/order-status.md) | the card's Hits |
| changing money, currency, tax, the ledger, the order's total | [money-and-cart](../money-and-cart/AGENTS.md) | that module map |
| changing bookings | [reservation](objects/reservation.md), [entry-pass](objects/entry-pass.md) | the card's Hits |
| changing chat | [thread](objects/thread.md) | the card's Hits |
| changing the delivery estimate | [delivery-estimate](objects/delivery-estimate.md) | the card's Hits |
| touching `pq/` | [pq-primitives](objects/pq-primitives.md) | the card: what is and is not on a live path |
| asking whether a module is used by the deployed product | [CONTEXT.md](CONTEXT.md), then [effects/consumers.md](effects/consumers.md) | the module's row |
