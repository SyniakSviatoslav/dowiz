---
type: object
cluster: einfile
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/einfile-image/src/lib.rs
description: live - the einfile image: 8-byte cells, two superblocks, a partition table, an append-only arena of checksummed objects
---

# Image format

The image: one byte array holding a store; every stored thing of the product is one of these.

## Why this shape

Two superblocks at fixed places and an append-only arena give a commit that is one superblock write: a reader
picks the VALID superblock with the higher generation, and a newer valid one that names an offset outside the
image or a bad partition table is a refusal, not a fallback (`crates/einfile-image/src/lib.rs:15-17`).

## Shape

- cells 0..15 superblock A, cells 512..527 superblock B, cells 1024.. the arena
  (`crates/einfile-image/src/lib.rs:5-7`)
- the superblock's 16 cells: magic `BEBOPST1`, version 2, generation, the partition table's cell, `arena_used`,
  and on to a CRC-32 of cells 0..14 in cell 15 (`crates/einfile-image/src/lib.rs:9-14`); as constants `SB_*` in
  `crates/einfile-image/src/format.rs:12-42`
- an object: header cell 0 is the layout digest and the length in cells, header cell 1 is the payload's CRC-32
  and the generation, then the payload (`crates/einfile-image/src/lib.rs:19-21`)
- a `ref` is an object-relative signed cell offset; 0 is null (`crates/einfile-image/src/lib.rs:22-23`)
- limits: `MAX_OBJ_CELLS`, `MAX_GENERATION`, `MAX_KEY_BYTES = 65_535` (`crates/einfile-image/src/format.rs:58-65`)
- `pub struct Store`, `Superblock`, `View`: `crates/einfile-image/src/lib.rs:78`, `:84`, `:167`
- normative text: `docs/FORMAT-EINFILE-v2.md`

## Connected to

- **owns:** [kv-layout](kv-layout.md) and [event-log](event-log.md), the two layouts inside an image
- **a second implementation of:** `bebop-lang/selfhost/prelude/store.bp`
- **joins:** `einfile-crc` for the checksum

## If you change this

- **Hits:** every image every venue has stored, and every reader of the bytes. This tree holds several:
  this crate, the Bebop original, the wasm reader in `crates/dowiz-hub-wasm`, `einfile-reader`, and `einfile-ffi`
  through Python; `crates/dowiz-hub-wasm/gate.sh` runs several readers over the same files and names any that
  disagree, and `tools/gates/conformance.sh` drives the C ABI. The normative document must move in the same
  change. `FORMAT_VERSION` is `crates/einfile-image/src/format.rs:12`.
- **Does not hit:** what the product puts IN an image: that is `dowiz-hub`'s
  ([order-log](../../dowiz-hub/objects/order-log.md), [record-table](../../dowiz-hub/objects/record-table.md)).

## Surfaces

| Surface | Role |
|---|---|
| `dowiz-hub` | reads and writes images through `einstore` |
| `ui-room` | the kitchen tablet writes log records through the committed `tablet.wasm` |
| `gates-deploy` | cross-checks the readers |

## See

- Source: [lib.rs](../../../../crates/einfile-image/src/lib.rs), [format.rs](../../../../crates/einfile-image/src/format.rs)
- Normative: [FORMAT-EINFILE-v2.md](../../../../docs/FORMAT-EINFILE-v2.md)
