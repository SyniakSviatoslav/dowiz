# kernel effects: what would a change hit

One job: route a change under `kernel/` to what it reaches.

## I am changing...

| Change | Open | Hits |
|---|---|---|
| one of the eight paths the Worker imports | [facade](../objects/facade.md) | the Worker's build; the behaviour is in `dowiz-core` |
| a re-export line or shim for another module | [dowiz-core consumers](../../dowiz-core/effects/consumers.md), that module's row | leftover crates and this crate's tests; no deployed caller found |
| one of the facade's own 18 modules | [CONTEXT.md](../CONTEXT.md), the dependants list | leftover crates, `kernel/src/bin/`, tests; no deployed caller found |
| the feature `json-api` | [facade](../objects/facade.md) | what the Worker links |
| the feature `wasm` or `kernel/pkg/` | [CONTEXT.md](../CONTEXT.md) | `web/` (leftover); the committed `pkg` is not rebuilt by the deploy |
| another feature (`pq`, `gpu`, `telemetry`, ...) | `kernel/Cargo.toml`, its header comment | nothing deployed; the Worker enables `json-api` only |
| `kernel/benches/` | not traced | no `bench` step is in `.github/workflows/ci.yml` at this commit |

## What points in from outside the tree

Not known; no other repository was opened.

## Check

`python3 -I map/_tools/links.py` exits 0.
