# einfile effects: what would a change hit

One job: route a change in the storage library to what it reaches. The rule of this module: a change to written
bytes is not finished until every reader of those bytes has moved.

## I am changing...

| Change | Open | Hits |
|---|---|---|
| superblock, object header, CRC, partition table | [image-format](../objects/image-format.md) | every stored image; every reader; `docs/FORMAT-EINFILE-v2.md` |
| KV roots, index or blob packing, deltas, compaction | [kv-layout](../objects/kv-layout.md) | stored catalogues, tables, settings; snapshot roots |
| log roots, records, flags | [event-log](../objects/event-log.md) | stored order logs, stock logs, log images; `tablet.wasm` |
| a path re-exported by `einstore` | [CONTEXT.md](../CONTEXT.md), the facade row | `dowiz-hub`, `crates/dowiz-hub-wasm`, `kernel` with its `einstore` feature |
| `einfile-io`: device, commit plan, writer | [CONTEXT.md](../CONTEXT.md) | native writers and `einfile-ffi`; the hub passes bytes in memory, and whether it uses the device path was not traced |
| `einfile-sig-mldsa` | [CONTEXT.md](../CONTEXT.md) | the hub's sealed documents (`crates/dowiz-hub/src/doc_seal.rs`); `es-bench` |
| `einfile-sync`, `einfile-reader`, `einfile-ffi`, `einfile-log-kani`, `es-bench` | [CONTEXT.md](../CONTEXT.md) | gates and CI only; no deployed caller found |

## The readers of one image, in this tree

| Reader | Where |
|---|---|
| the library | `crates/einfile-image`, `crates/einfile-kv`, `crates/einfile-log` |
| the Bebop originals | `bebop-lang/selfhost/prelude/store.bp`, `bebop-lang/selfhost/std/kv.bp` |
| the browser reader | `crates/dowiz-hub-wasm/src/lib.rs` |
| the checked reader tool | `crates/einfile-reader` |
| the C ABI through Python | `crates/einfile-ffi`, `bindings/python/einstore.py` |

`crates/dowiz-hub-wasm/gate.sh` and `tools/gates/conformance.sh` run readers over the same fixture files; which
of the five each gate covers was read from their headers only.

## What points in from outside the tree

Not known for code: the crates carry MIT and Apache licences and READMEs written for outside users, and whether
another repository holds a copy was not checked. Every venue's stored images and off-site backups are in these
formats.

## Check

`python3 -I map/_tools/links.py` exits 0.
