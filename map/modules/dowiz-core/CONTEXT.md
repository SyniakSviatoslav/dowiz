# dowiz-core: how to walk it

One job: separate the small part of this crate the deployed product uses from the large part it does not. Paths
are under `crates/dowiz-core/src/`. Counts come from [effects/consumers.md](effects/consumers.md), which searches
`dowiz_core::<mod>` and, through the facade, `dowiz_kernel::<mod>`.

## The 12 modules the deployed code names

"Deployed code" is `workers/api/src` and `crates/dowiz-hub/src`, plus browser files that name a module in a
comment or a generated header.

| Module | What | Named by (non-test files) | Card |
|---|---|---|---|
| `order_machine` | `OrderStatus`, the allowed transitions, the graph self-checks | `workers/api/src/command/refund.rs`, `workers/api/src/courier/run.rs`, `workers/api/src/rebuild.rs`, `crates/dowiz-hub/src/glue/orders.rs` | [order-status](objects/order-status.md) |
| `json_api` | the JSON order bridge: place an order, apply an event | `workers/api/src/lib.rs:3` says every order decision goes through it | [kernel-order](../money-and-cart/objects/cart/kernel-order.md) |
| `money` | `Money`, `Currency`, the micro scale | 12 Worker files, 2 hub files | [money](../money-and-cart/objects/money/money.md), [currency](../money-and-cart/objects/money/currency.md) |
| `tax` | the tax law | 16 Worker files, 4 hub files | [tax-law](../money-and-cart/objects/money/tax-law.md) |
| `ledger_account` | the double-entry journal | 10 Worker files | [wallet-journal](../money-and-cart/objects/money/wallet-journal.md) |
| `reservation` | the booking state machine and policy | `workers/api/src/booking.rs` and five files under `workers/api/src/booking/`; `crates/dowiz-hub/src/tables.rs` | [reservation](objects/reservation.md) |
| `pass` | the signed claim behind a booking's QR | `workers/api/src/booking.rs`, `workers/api/src/booking/pass.rs` | [entry-pass](objects/entry-pass.md) |
| `thread` | an append-only message log between the parties to an order | `workers/api/src/social.rs`, `workers/api/src/social/inbox.rs`, `workers/api/src/social/party.rs` | [thread](objects/thread.md) |
| `eta` | the delivery estimate | `workers/api/src/eta.rs`, `workers/api/src/live_eta.rs`, `workers/api/src/owner.rs` | [delivery-estimate](objects/delivery-estimate.md) |
| `fulfilment` | the three fulfilment kinds (`crates/dowiz-core/src/fulfilment.rs:8`) | `workers/api/src/services/ordering/fulfilment.rs`; generated into `lib/vocab.js` | [vocab](../ui-lib/objects/vocab.md) |
| `pq` | ML-KEM, ML-DSA, Keccak, the backup seal | `workers/api/src/cloud/seal.rs`, `workers/api/src/hubdo/publish/root.rs`, `crates/dowiz-hub/src/shred.rs` | [pq-primitives](objects/pq-primitives.md) |
| `sha256_hw` | a hardware SHA-256 path | one hub file | none |

## The other 218

No file of `worker-api`, `dowiz-hub`, a `ui-*` module or `watch` names them.

| Group | Count | What that means |
|---|---|---|
| named only by `kernel` | 186 | re-exported by the facade and used, if at all, by the facade's own code and tests |
| named by a leftover crate too (`engine`, `agent-lane`, `mesh-adapter`, `adapters`, `bebop-lang`, `tools-misc`, `wasm`) | 25 | live only if that crate is; none of those is deployed (see [inventory](../../inventory.md)) |
| named by no file outside the crate | 7 | `complex`, `context_pruner`, `krylov`, `ntt`, `quantum`, `span`, `tri_state` |

This is a search for module paths, not a reachability proof: a module used through a re-exported item, or only by
another module of this crate, shows no outside mention. Before calling one of the 218 dead, grep its items.
They are leftover in this map's terms: compiled into the crate the Worker links, with no deployed caller found.
They have no cards.

## Names that mislead

| Name | Here | Elsewhere |
|---|---|---|
| `catalog` | a kernel catalogue module, named only by `kernel` | `dowiz_hub::catalog`, the venue's menu image, which is the live one |
| `event_log` | the kernel's event log, named by `kernel` and the agent lane | `dowiz_hub::Hub`, the order log the product stores |
| `ledger` / `ledger_account` | `ledger_account` is the journal the Worker uses | [order-ledger](../money-and-cart/objects/money/order-ledger.md), inside the order |
| `pass` | a booking's QR claim | "the pass" in a kitchen |
| `router`, `mesh`, `gossip` | mathematics and protocol modules with no deployed caller | the Worker's `router` |
| `kernel` | the crate `kernel/` is a FACADE over this crate | "the kernel" in comments usually means code that lives here |

## Check

`python3 -I map/_tools/consumers.py` regenerates the counts; `python3 -I map/_tools/links.py` exits 0.
