# loose-ts: module map

One module map of the [general map](../../AGENTS.md). Eighteen TypeScript and shader files left at the top of
the tree from the removed frontend: `arc/`, `environment/`, `geo/`, `mode/`, `offline/`, `microphysics/`,
`agent-governance/`, `webgl/` and `expanded-types.ts`. Universe: ghost. They import one another and nothing
builds, tests or serves them. Read at commit `27694a89` on 2026-12-20; all last changed 2026-09-06.

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | why it is a ghost, its nouns, the live nouns it resembles |

No cards and no effects index: a ghost module gets its nouns in a table. Do not link to these files as the
product's behaviour.

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| looking for the offline queue | [outbox](../ui-lib/objects/outbox.md), not `offline/OfflineQueue.ts` | |
| looking for maps or geography | [delivery-estimate](../dowiz-core/objects/delivery-estimate.md) and the apps' map scripts, not `geo/GeoEngine.ts` | |
| asked whether these can be deleted | [CONTEXT.md](CONTEXT.md), "What still names them" | the operator decides |
