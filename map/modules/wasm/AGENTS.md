# wasm: module map

One module map of the [general map](../../AGENTS.md). The crate `dowiz-wasm` in `wasm/`: a `wasm-bindgen` bridge
that shows the engine's field to JavaScript, with a small demo. Universe: leftover. Read at commit `27694a89` on
2026-12-20: 10 files, last changed 2026-09-06.

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | why it is leftover, its nouns, the deployed wasm files it is not |

No cards and no effects index: a leftover module gets its nouns in a table.

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| looking for the wasm a browser actually loads | [ui-room](../ui-room/CONTEXT.md), "The two crates" | `board.wasm`, `tablet.wasm`, `verify.wasm` |
| changing `engine/` or `kernel/` | [CONTEXT.md](CONTEXT.md) | this crate builds against both |
