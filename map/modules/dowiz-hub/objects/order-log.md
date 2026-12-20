---
type: object
cluster: dowiz-hub
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-hub/src/lib.rs
description: live - `Hub`, one venue's append-only order log with chained ids
---

# Order log

`Hub`: one venue's order log held in memory as an einfile store image; in product words, "the venue's orders".

## Why this shape

An order's state is a fold over what happened to it, so the log is the truth and every projection is rebuilt from
it (`crates/dowiz-hub/src/lib.rs:10-14`). The crate never interprets an order: `append` takes the kernel's order
JSON as opaque bytes (`crates/dowiz-hub/src/log.rs:100-102`). Reading one order walks the chain, O(n) in the log,
stated as a known cost (`crates/dowiz-hub/src/lib.rs:16-21`).

## Shape

- `pub struct Hub { store, seen, entropy }`: `crates/dowiz-hub/src/lib.rs:126`
- born and loaded: `create`, `create_sized`, `load`, `load_since` (`crates/dowiz-hub/src/log.rs:15`, `:19`, `:27`, `:37`)
- saved: `to_bytes`, `to_bytes_trimmed` (`crates/dowiz-hub/src/log.rs:64`, `:76`)
- written: `append(kind, order_id, order_json, seq, actor_pubkey)` (`crates/dowiz-hub/src/log.rs:103`)
- read: `events`, `appended`, `history`, `order`, `orders`, `checkpoints`, `reveals`, `quarantined`
  (`crates/dowiz-hub/src/read.rs:42`, `:69`, `:98`, `:120`, `:136`, `:155`, `:164`, `:24`)
- integrity: `chain_check`, `tip`, `holds`, `set_entropy`, `set_sha256` (`crates/dowiz-hub/src/chain.rs:58`, `:72`,
  `:83`, `:92`, `:102`); three id schemes are readable (`crates/dowiz-hub/src/chain/scheme.rs:102`)
- sizes: born at `DEFAULT_IMAGE_BYTES`, grows by doubling, no ceiling (`crates/dowiz-hub/src/lib.rs:115-123`)

## Connected to

- **owns:** [event-kind](event-kind.md), the payload of every record
- **owned by:** the Worker's Durable Object, which loads and saves the bytes (`workers/api/src/hubdo.rs:130`)
- **joins:** `einstore::Store` (`crates/dowiz-hub/src/lib.rs:109`), the `einfile` module
- **looks like but is not:** [log-image](log-image.md), the append log for records that are not orders

## If you change this

- **Hits:** the record payload is a stored format: every venue's saved log, the archives the Worker rotates out
  (`workers/api/src/hubdo/archives.rs:46`), and the browser readers: `tablet.wasm` links this crate
  (`crates/dowiz-hub-wasm/Cargo.toml:56`), and the default reader in `crates/dowiz-hub-wasm` parses the same
  chained log without it (`crates/dowiz-hub-wasm/src/lib.rs:1-6`), so it is a second implementation to keep in
  step. A format change needs its migration law (`tools/gates/migration-law.sh`). The id scheme is switched per
  venue by the Worker (`workers/api/src/scheme.rs`).
- **Does not hit:** the catalogue, settings or any keyed record: those are other images
  ([record-table](record-table.md), [catalog-image](catalog-image.md)), loaded and saved separately.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | loads, appends, saves; 7 non-test files call `Hub::load` |
| `ui-room` | the kitchen tablet writes records through `tablet.wasm`; which pages load the reader was not traced |

## See

- Source: [lib.rs](../../../../crates/dowiz-hub/src/lib.rs), [log.rs](../../../../crates/dowiz-hub/src/log.rs)
