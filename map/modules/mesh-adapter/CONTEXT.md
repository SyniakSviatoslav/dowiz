# mesh-adapter: what it is and why it is leftover

## Why leftover

- The Worker's manifest does not link it (`workers/api/Cargo.toml:29-36`).
- Its manifest has path dependencies that point OUTSIDE this repository (`mesh-adapter/Cargo.toml`), so a fresh
  checkout of this tree alone cannot build it. No job in `.github/workflows/ci.yml` tests it.
- [modules](../../effects/modules.md) lists no file of another module naming it.

## Nouns

| Noun | Where | What |
|---|---|---|
| the adapter | `mesh-adapter/src/lib.rs` | one source file; by its header, the only new production code of its plan: the kernel as consumer and driver of an external delivery protocol |
| firewall proof | `mesh-adapter/proofs/`, `mesh-adapter/tests/firewall.rs` | a script and a test that show a forbidden import fails |
| vocabulary test | `mesh-adapter/tests/` (six files) | pins the words shared with the protocol |

Read from the manifest, the `lib.rs` header and file names.

## What still touches it

- depends on: `dowiz-kernel` by path, and two crates outside the tree
- depended on by: nothing found

## Names that mislead

| Name | Here | Also |
|---|---|---|
| "mesh" | this adapter and the `node/` crate in [adapters](../adapters/AGENTS.md) | the root `README.md` and `DECISIONS.md` use the word for the product's direction; the deployed product is one Worker with a Durable Object per venue ([venue-object](../worker-api/objects/venue-object.md)) |
| `bebop2/` at the repo root | one Markdown file, in [spikes-and-output](../spikes-and-output/AGENTS.md) | the external protocol this crate points at |
