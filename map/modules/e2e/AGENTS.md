# e2e: module map

One module map of the [general map](../../AGENTS.md). The browser journeys and live audits under `e2e/`.
Universe: mixed by folder. `flows/`, `kit-regression/`, `gates/` and `walk/` are called by the deploy, the gate
table or CI and drive the deployed product; `tests/` and the folders around it are a TypeScript suite that only
the manual `visual` workflow names, which describes itself as "legacy stack". Read at commit `27694a89` on
2026-12-20: 246 files, of which 135 are under `tests/`.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | every folder with its universe and the evidence for it; the flows by number |
| [objects/](objects/_index.md) | card: the flow run |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X": which journey drives it |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing a screen a journey drives (ids, labels, order of steps) | [effects/CONTEXT.md](effects/CONTEXT.md) | the flow file named |
| adding or changing a flow | [flow-run](objects/flow-run.md) | the card's Hits |
| asking whether a folder here still runs | [CONTEXT.md](CONTEXT.md) | its row |
