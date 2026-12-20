# engine: module map

One module map of the [general map](../../AGENTS.md). The crate `dowiz-engine` in `engine/`: a physics-style
field render engine with no DOM. Universe: leftover. Nothing deployed links it; CI still tests it. Read at commit
`27694a89` on 2026-12-20: 55 files, last changed 2026-09-06.

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | why it is leftover, its nouns, what still depends on it |

No cards and no effects index: a leftover module gets its nouns in a table. If the crate is linked into the
Worker or an app again, card it then.

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| asked to change the UI a venue or customer sees | not here: [ui-store](../ui-store/AGENTS.md), [ui-room](../ui-room/AGENTS.md), [ui-admin](../ui-admin/AGENTS.md) | |
| changing the kernel and wondering whether this breaks | [CONTEXT.md](CONTEXT.md), "What still touches it" | the CI job named |
