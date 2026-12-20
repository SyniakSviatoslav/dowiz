---
type: object
cluster: einfile
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/einfile-kv/src/lib.rs
description: live - the KV layout: sorted keys and values in index and blob objects, three root versions told apart by the root
---

# KV layout

The KV layout: a sorted map of byte keys to byte values inside one image.

## Why this shape

Keys are kept SORTED, which is what makes a prefix scan possible for the hub's tables. Versions live together and
the root says which: v1 stored one byte per cell; v2 packs eight bytes to a cell because a 530 KB catalogue was a
4.2 MB image; v3 is a v2 base plus a chain of delta records so a write appends instead of rewriting
(`crates/einfile-kv/src/lib.rs:3-27`). The snapshot root is folded over BYTES, so a v1 and a v2 image of the same
entries give the same root (`crates/einfile-kv/src/lib.rs:16-19`).

## Shape

- v1 root, 5 cells: `{n, ref KIDX, ref KBLOB, ref VIDX, ref VBLOB}` (`crates/einfile-kv/src/lib.rs:5-9`)
- v2 root, 6 cells, with `VERSION=2` and byte offsets (`crates/einfile-kv/src/lib.rs:11-14`)
- v3 root, 8 cells, with a delta chain (`crates/einfile-kv/src/lib.rs:27-29`)
- `pub struct Kv`, `DIGEST_KV_ROOT`, `VERSION = 2`: `crates/einfile-kv/src/lib.rs:74`, `:82`, `:87`
- `check_entry(klen, vlen)`, `compacted_from`, `compacted_from_fit`: `crates/einfile-kv/src/lib.rs:102`, `:419`,
  `:444`
- an old image stays at its version until compacted; a fresh image is v2; an unknown version is refused
  (`crates/einfile-kv/src/lib.rs:21-25`)
- reached by callers as `einstore::kv` (`crates/einstore/src/lib.rs:17`)

## Connected to

- **owned by:** [image-format](image-format.md)
- **joins:** the hub's `KvImage`, `Table` and `Catalog`
  ([record-table](../../dowiz-hub/objects/record-table.md), [catalog-image](../../dowiz-hub/objects/catalog-image.md))
- **a second implementation of:** `bebop-lang/selfhost/std/kv.bp`

## If you change this

- **Hits:** every stored catalogue, table and settings image; the readers listed on
  [image-format](image-format.md); the Worker's compaction route, which writes images back to v2 before a
  rollback (`workers/api/src/hubdo/route.rs:27`). The snapshot root is compared across readers, so a change to
  the fold changes every published root.
- **Does not hit:** the order log, which is the other layout.

## Surfaces

| Surface | Role |
|---|---|
| `dowiz-hub` | the only deployed caller, through `einstore` |

## See

- Source: [lib.rs](../../../../crates/einfile-kv/src/lib.rs)
