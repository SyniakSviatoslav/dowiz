# einfile: module map

One module map of the [general map](../../AGENTS.md). The einfile family is the storage library: one image file
holding a keyed store or a chained event log, with no SQL and no server. Twelve crates under `crates/`: ten
`einfile-*`, the facade `einstore`, and the benchmark `es-bench`. Universe: live for the seven crates the hub
links, directly or through the facade; the other five have no deployed caller. Read at commit `27694a89` on
2026-12-20.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | each crate, what it is, who links it, and its universe |
| [objects/](objects/_index.md) | cards for the three stored formats: the image, the KV layout, the event log |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in the storage library": what it hits |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing the bytes of an image (superblock, objects, CRC) | [image-format](objects/image-format.md) | the card's Hits |
| changing how keys and values are laid out | [kv-layout](objects/kv-layout.md) | the card's Hits |
| changing how log records are laid out or chained | [event-log](objects/event-log.md) | the card's Hits |
| asking which crate a path like `einstore::kv::Kv` is in | [CONTEXT.md](CONTEXT.md), the facade row | the crate named there |
| asking what the product stores in these formats | [dowiz-hub](../dowiz-hub/AGENTS.md) | that module map |
