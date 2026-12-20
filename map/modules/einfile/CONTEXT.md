# einfile: how to walk it

One job: name each crate of the storage library, who links it, and whether the deployed product reaches it.
"Links" is read from each `Cargo.toml`. The hub is the only deployed entry: `crates/dowiz-hub/Cargo.toml:14`
(`einstore`), `:46` (`einfile-sig-mldsa`), `:71` (`einfile-log`).

## Crates

| Crate | What | Links | Linked by | Universe |
|---|---|---|---|---|
| `einfile-crc` | zlib CRC-32 on CPU instructions, tables as fallback | - | `einfile-image` | live |
| `einfile-image` | the format: cells, two superblocks, the partition table, objects; `no_std` | `einfile-crc` | `einfile-kv`, `einfile-log`, `einfile-io`, `einstore`, `einfile-sync`, `einfile-reader` | live |
| `einfile-kv` | the KV layout and its readers; `no_std` | `einfile-image` | `einfile-io`, `einstore`, `einfile-reader` | live |
| `einfile-log` | the chained event log; `no_std` | `einfile-image` | `einfile-io`, `einstore`, `dowiz-hub`, `einfile-sync`, `einfile-reader` | live |
| `einfile-io` | the device a store is written through, the commit plan, the writer, the crash harness | `einfile-image`, `einfile-kv`, `einfile-log` | `einstore`, `einfile-ffi` | live |
| `einstore` | THE FACADE: re-exports the four above under the paths callers already used (`crates/einstore/src/lib.rs:16-20`), plus `nodekey`, `proj`, `zset`, `merkle` | the four above | `dowiz-hub`, `crates/dowiz-hub-wasm`; `kernel` optionally (`kernel/Cargo.toml:166`) | live |
| `einfile-sig-mldsa` | ML-DSA-65 behind `einfile_log::doc::{Signer, Verifier}`, for a sealed image | `einfile-log`, and the external crates `fips204`, `sha2` | `dowiz-hub`, `es-bench` | live |
| `einfile-sync` | one sync session between two logs | `einfile-image`, `einfile-log` | no crate in this tree | leftover: no deployed caller found |
| `einfile-reader` | an image opened and checked: every KV entry, every log record, or a document | `einfile-image`, `einfile-kv`, `einfile-log` | no crate; the gate `tools/gates/reader-repro.sh` | leftover: a tool |
| `einfile-ffi` | a C ABI over the KV database | `einfile-io` | no crate; the gates `tools/gates/conformance.sh`, `tools/gates/ffi-readers.sh` through `bindings/python/einstore.py` | leftover: a second reader for gates |
| `einfile-log-kani` | Kani proof harnesses over small pure functions of the log and the image | `einfile-log`, `einfile-image` | no crate | leftover: proofs |
| `es-bench` | the benchmark, as a library and a binary, against `redb`, `heed`, `rusqlite` | `einstore`, `einfile-io`, `einfile-sig-mldsa` | no crate | leftover: a benchmark |

CI tests the seven live crates and `einfile-sync` by name (`.github/workflows/ci.yml:41-47`).

## Where the formats are described

- the image: `docs/FORMAT-EINFILE-v2.md`, normative (`crates/einfile-image/src/lib.rs:1-2`); names and limits in
  `crates/einfile-image/src/format.rs`
- the layouts' first writers are Bebop programs: `bebop-lang/selfhost/prelude/store.bp`,
  `bebop-lang/selfhost/std/kv.bp`. The Rust crates are a second implementation of the same bytes
- sync: `docs/design/MESH-TRANSPORT-OVER-EINFILE.md`

## Names that mislead

| Name | Here | Elsewhere |
|---|---|---|
| `einstore` | a facade crate with almost no code of its own | the library's old single crate; comments still say "einstore" for all of it |
| `evlog` | `einstore::evlog` is `einfile_log` | `dowiz_core::event_log`, the kernel's event store, which the deployed product does not use |
| `Store` | `einfile_image::Store`, an image in memory (`crates/einfile-image/src/lib.rs:78`) | `dowiz_hub::Hub`, which wraps one |
| `verify` | `einstore::verify`, load-time checks | `workers/api/public/store/verify.js`, the receipt verifier |
| "cell" | one `i64`, 8 bytes; every offset in the format is in cells | - |

## Check

`python3 -I map/_tools/links.py` exits 0. Link columns: `grep -n '^einfile\|^einstore' crates/<crate>/Cargo.toml`.
