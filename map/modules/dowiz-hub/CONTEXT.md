# dowiz-hub: how to walk it

One job: name every source module of the crate once, by what it stores or decides. A venue is a handful of images
(byte arrays the caller loads and saves); each module here owns one image shape or one rule over it. Nothing in the
crate does I/O: the Worker loads bytes, calls in, and saves the bytes it gets back.

## The four image shapes

Every stored thing is one of these. The cards are in [objects/](objects/_index.md).

| Shape | Type | Mutability | Used for |
|---|---|---|---|
| order log | `Hub` (`crates/dowiz-hub/src/lib.rs:126`) | append only, chained ids | order events |
| keyed table | `Table` (`crates/dowiz-hub/src/table.rs:42`) | put, replace, remove, with indexes | most venue records the Worker keeps (24 Worker files load one) |
| KV image | `KvImage` (`crates/dowiz-hub/src/kvimage.rs`, crate-private) behind `Catalog`, `Posts`, `roster`, `settings`, and under `Table` itself | put and remove by key | the catalogue and other small keyed sets |
| log image | `LogImage` (`crates/dowiz-hub/src/logimage.rs:68`) | append only, kind and subject per entry | records that are not orders: consent, campaigns, journals |

`StockLog` (`crates/dowiz-hub/src/stock.rs:141`) is a fifth, specialised append log for stock movements; it has no
card.

## Source modules

Paths are under `crates/dowiz-hub/src/`. "Outside" is the count of files of other modules that name the module, from
[effects/consumers.md](effects/consumers.md).

| Group | Modules (outside files) | What |
|---|---|---|
| order log | `lib.rs`, `log.rs`, `read.rs`, `event.rs`, `chain.rs`, `error.rs`, `usage.rs`, `rotate.rs`, `quarantine.rs` | the log: born, appended, read back, chained, rotated; records it cannot read are quarantined, not refused |
| image shapes | `table` (75), `logimage` (38), `kvimage.rs`, `kvload.rs` (test oracle only), `pack` (3) | the three other shapes, and the compressed envelope of a backup |
| menu | `catalog` (75), `modifiers` (6), `allergens` (6), `sense` (16), `import` (12), `media` (1), `promo` (10) | the venue and its menu; what a customer may change on a dish; import from a file |
| kitchen | `stock` (147), `prep` (31), `forecast` (3) | deterministic stock, semi-finished products, the prep forecast |
| the room | `room` (23), `tables` (15), `block` (21), `glue` (14) | sittings and payments, the floor plan, blocks of a sitting, the hub and kitchen gluing check |
| people | `consent` (28), `forget` (0), `shred` (0), `redact` (3), `roster` (1), `caps` (19), `token` (2) | who may be sent what, forgetting a person, staff capabilities, bearer tokens |
| venue | `settings` (49), `features` (5), `hours` (11), `tz` (73), `zone` (2), `brand` (1), `palette` (2), `activation` (1), `lang` (22) | configuration, opening hours, local time, delivery zones, colours, the language set |
| ranking | `rank` (1), `snn` (4), `graph` (1) | integer ranking of dishes, the shadow network, the hub as a folded graph |
| speech and posts | `voice` (6), `post` (3) | voice commands classified deterministically; public posts |
| integrity | `crypto` (6), `doc_seal` (0), `drill` (1), `minijson` (3) | sha2-based primitives, the document seal, the restore drill, the tiny JSON reader |

Three show 0. `shred` is behind the Cargo feature `shred`, off by default (`crates/dowiz-hub/src/lib.rs:75-77`), and
no file under `workers/api/src` holds the word. `doc_seal` is named by no file under `workers/api/src` either. Both
read as not wired into the Worker; whether another reader uses them was not checked. `forget` is not named by module
path outside the crate; the Worker's own `forget` modules were not traced into it.

## Names that mislead

| Name | Here | Elsewhere |
|---|---|---|
| `Hub` | the ORDER LOG of one venue, nothing more | "hub" in product words is the venue; `HubImages` is the Worker's Durable Object |
| `table` / `tables` | `table` is the keyed record store; `tables` is the restaurant's furniture | - |
| `Catalog` | the venue's menu image (`crates/dowiz-hub/src/catalog.rs:58`) | `PriceCatalog` in `dowiz-core`, no deployed caller |
| `Event` | an order log event with the kernel's order JSON (`crates/dowiz-hub/src/event.rs:104`) | domain events of `dowiz-core`'s order machine |
| `log` / `logimage` | `log.rs` is the order log's image; `logimage` is the append log for everything else | - |
| `quarantine` | a record whose CRC or payload fails is kept and listed | `workers/api/src/quarantine.rs`, records this build cannot read |

## Check

`python3 -I map/_tools/consumers.py` regenerates the outside counts; `python3 -I map/_tools/links.py` exits 0.
