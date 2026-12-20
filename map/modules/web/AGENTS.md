# web: module map

One module map of the [general map](../../AGENTS.md). The folder `web/`: a small Node-served UI that loads the
kernel's wasm and draws three demonstrations. Universe: leftover, with one open question: the repo root's
`wrangler.toml` names a Pages project whose output directory is `web`, and whether that project is published is
NOT established. The deployed Worker serves `workers/api/public` only. Read at commit `27694a89` on 2026-12-20: 54 files, last changed 2026-09-06.

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | why it is leftover, its nouns, what is not known |

No cards and no effects index: a leftover module gets its nouns in a table.

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing what a customer sees | [ui-store](../ui-store/AGENTS.md), not here | |
| changing the kernel's wasm exports | [CONTEXT.md](CONTEXT.md) | this folder is a reader of them |
