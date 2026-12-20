# dowiz-hub effects: what would a change hit

One job: route a change inside this crate to the cards and lists to open. File lists are generated:
[consumers.md](consumers.md).

## I am changing...

| Change | Open | Hits outside the crate |
|---|---|---|
| how an order record is laid out, chained or read | [order-log](../objects/order-log.md) | stored logs; `tablet.wasm` (rebuild and commit it: the deploy compares `tablet.wasm.src`) and the separate reader in `crates/dowiz-hub-wasm`; `tools/gates/migration-law.sh` |
| the set of event kinds | [event-kind](../objects/event-kind.md) | `workers/api/public/lib/replica.js`; `tools/gates/event-kinds.sh` |
| `Table`'s keys, indexes or ceiling | [record-table](../objects/record-table.md) | every Worker module that keeps a table |
| the menu's keys or the JSON in them | [catalog-image](../objects/catalog-image.md) | the Worker's catalogue writers, pricer and menu route |
| `LogImage`'s payload or pruning | [log-image](../objects/log-image.md) | the Worker's consent, campaign and journal logs |
| the id scheme, nonces or `chain_check` | [order-log](../objects/order-log.md), [log-image](../objects/log-image.md) | `workers/api/src/scheme.rs`; the nightly chain check; `tools/gates/scheme-armed.sh` |
| payment conversion in `room/pay` | [payment-fx](../../money-and-cart/objects/fx/payment-fx.md) | the room app's copy; see the general map's copies table |
| a rule module (`stock`, `consent`, `hours`, `tz`, `promo`, `settings`...) | its row in [CONTEXT.md](../CONTEXT.md), then [consumers.md](consumers.md) | the Worker files that row lists; no card exists for these |
| a public item's name or signature | [consumers.md](consumers.md), its module's row | `worker-api` first; `crates/dowiz-hub-wasm` links this crate optionally |

## What points in from outside the tree

Not known for code. For data: every venue's stored images are in these formats, and off-site backups in the venue's
own bucket hold packed copies (`crates/dowiz-hub/src/pack.rs`, `workers/api/src/cloud.rs`).

## Check

`python3 -I map/_tools/consumers.py` was rerun after the crate's `pub mod` list changed, and
`python3 -I map/_tools/links.py` exits 0.
