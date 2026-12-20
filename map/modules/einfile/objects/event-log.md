---
type: object
cluster: einfile
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/einfile-log/src/lib.rs
description: live - the chained event log layout: one object per record, each pointing at its predecessor, two versions
---

# Event log

The event log layout: an append-only chain of records in one image, each with a content id and the id before it.

## Why this shape

Unlike the KV layout it does not rewrite on a write: each record is its own object with a reference to its
predecessor, so an append allocates one object, relinks the root and commits, O(1)
(`crates/einfile-log/src/lib.rs:6-10`). This crate never hashes: which id scheme a record is under is the hub's
decision, carried in flag bits (`crates/einfile-log/src/lib.rs:40`).

## Shape

- v1 root 7 cells, v2 root 8 cells with `VERSION` (`crates/einfile-log/src/lib.rs:14`, `:24`)
- a v2 record: `actor_seq`, payload length in bytes, a ref to the previous record, the content id (4 cells), the
  previous content id (4 cells), a flags cell, an optional actor key, then the payload packed eight bytes to a
  cell (`crates/einfile-log/src/lib.rs:25-37`)
- flags: `FLAG_ACTOR = 1`, `FLAG_SHA256 = 2`, `FLAG_NONCE_DERIVED = 4`; `NONCE_LEN = 16`
  (`crates/einfile-log/src/lib.rs:167-177`)
- `pub struct Record { id, prev, actor_pubkey, actor_seq, flags, payload }`: `crates/einfile-log/src/lib.rs:115`
- `VERSION = 2`, `MAX_VERSION = 2`, `pub struct EvLog`: `crates/einfile-log/src/lib.rs:150`, `:155`, `:180`
- `verify::{ChainMark, ChainScan}`, and `doc`, the signed document over a log:
  `crates/einfile-log/src/lib.rs:1212-1216`
- reached by callers as `einstore::evlog` (`crates/einstore/src/lib.rs:18`)

## Connected to

- **owned by:** [image-format](image-format.md)
- **joins:** the hub's `Hub`, `LogImage` and `StockLog`
  ([order-log](../../dowiz-hub/objects/order-log.md), [log-image](../../dowiz-hub/objects/log-image.md)), which
  decide the payload and the id scheme; `einfile-sig-mldsa` for `doc`'s signer
- **looks like but is not:** `dowiz_core::event_log`, which this layout was shaped for
  (`crates/einfile-log/src/lib.rs:3-4`) and which the deployed product does not use

## If you change this

- **Hits:** every stored order log, stock log and log image; a v1 store cannot hold flagged records, so the hub
  rebuilds a v1 log as v2 before writing one (`crates/einfile-log/src/lib.rs:122-124`). The browser readers in
  `crates/dowiz-hub-wasm`, `einfile-reader`, `einfile-sync` and the Kani harnesses read the same cells. A new
  flag bit must be known to the hub's `chain.rs`.
- **Does not hit:** keyed images.

## Surfaces

| Surface | Role |
|---|---|
| `dowiz-hub` | the deployed caller |
| `ui-room` | the kitchen tablet appends through `tablet.wasm` |

## See

- Source: [lib.rs](../../../../crates/einfile-log/src/lib.rs)
