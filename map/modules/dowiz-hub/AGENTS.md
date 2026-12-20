# dowiz-hub: module map

One module map of the [general map](../../AGENTS.md). `crates/dowiz-hub` is the crate that holds one venue's data
as pure logic: bytes in, bytes out, no filesystem, network, clock or randomness of its own
(`crates/dowiz-hub/src/lib.rs:1-8`). Universe: live, linked by the Worker (`workers/api/Cargo.toml:32`).
Read at commit `27694a89` on 2026-12-20: 337 tracked files, 53 source modules, 141 test files.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | every source module in one table, by what it stores; names that mislead |
| [objects/](objects/_index.md) | cards for the nouns other modules depend on: the order log, event kinds, the three image shapes |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in this crate": what it hits here and outside |
| [effects/consumers.md](effects/consumers.md) | generated: for each `pub mod`, the files of other modules that name it |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing how orders are stored or read | [order-log](objects/order-log.md), [event-kind](objects/event-kind.md) | the card's Hits |
| changing the menu's stored shape | [catalog-image](objects/catalog-image.md) | the card's Hits |
| adding a new kind of venue record | [record-table](objects/record-table.md) or [log-image](objects/log-image.md) | the card that fits: keyed and replaceable, or append-only |
| asking which module owns a rule (stock, consent, hours, promo...) | [CONTEXT.md](CONTEXT.md), its table | one row and its source file |
| asking who uses a module | [effects/consumers.md](effects/consumers.md) | its row |

## Not mapped here

`room/` payments are in [money-and-cart](../money-and-cart/AGENTS.md) (`payment-fx`). `stock/` (55 files), `room/`,
`consent/`, `doc_seal/`, `glue/`, `import/`, `prep/` and `block/` have a row in [CONTEXT.md](CONTEXT.md) and no card:
this map stopped at the storage nouns every other module reads through.
