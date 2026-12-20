---
type: object
cluster: dowiz-hub
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-hub/src/table.rs
description: live - `Table`, keyed records with indexes written in the same operation, in one image
---

# Record table

`Table`: a set of JSON records and the keys that find them, in one einfile KV image; what replaced the SQL tables.

## Why this shape

Every access path is a key written on purpose, and the image is the venue, so a record cannot belong to a guessed
venue (`crates/dowiz-hub/src/table.rs:3-14`). Each record stores the list of index keys it owns, so replacing or
removing a record removes its old index entries in the same operation (`crates/dowiz-hub/src/table.rs:16-23`).

## Shape

- `pub struct Table`, `pub enum TableError`: `crates/dowiz-hub/src/table.rs:42`, `:49`
- layout inside the KV: `r/<kind>/<id>` the record, `x/<index key>` an index entry, `i/<kind>/<id>` the keys a
  record owns (`crates/dowiz-hub/src/table.rs:25-30`)
- `create(ceiling_bytes)`, `load(bytes, ceiling_bytes)`, `to_bytes`, `dirty`, `usage`, `root`
  (`crates/dowiz-hub/src/table.rs:80`, `:88`, `:93`, `:99`, `:103`, `:109`)
- read: `get`, `has`, `all(kind)`, `scan(prefix)`, `lookup(key)` (`crates/dowiz-hub/src/table.rs:115`, `:119`,
  `:124`, `:141`, `:155`)
- write: `put`, `remove`, `rebuild_index` (`crates/dowiz-hub/src/table.rs:166`, `:198`, `:223`)
- ceiling: the caller passes it; the crate's refusal point is `CEILING_BYTES`, 10 MiB
  (`crates/dowiz-hub/src/lib.rs:123`)

## Connected to

- **owned by:** the Worker, which decides which kinds live in which table
- **joins:** `KvImage`, the crate-private KV holder underneath
- **looks like but is not:** `tables`, the restaurant's floor (`crates/dowiz-hub/src/tables.rs`)

## If you change this

- **Hits:** the key layout is a stored format in every venue's tables. 75 files of `worker-api` name
  `dowiz_hub::table` and 24 non-test Worker files call `Table::load`; the list is in
  [consumers](../effects/consumers.md), row `table`. An index key shape is chosen by each caller, so a change to
  how `put` treats keys reaches all of them.
- **Does not hit:** the order log or the log images: appends do not go through a table.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | the only caller outside the crate |

## See

- Source: [table.rs](../../../../crates/dowiz-hub/src/table.rs)
