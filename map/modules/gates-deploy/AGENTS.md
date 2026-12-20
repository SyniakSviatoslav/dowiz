# gates-deploy: module map

One module map of the [general map](../../AGENTS.md). What checks the tree and puts it into production:
`tools/gates/`, `tools/deploy/`, `tools/evals/`, `tools/live-proof/`, `tools/live-checks/`, `tools/verify/`,
`tools/ci/`, `tools/restore-drill/`, `tools/seal-open/`, `.github/` and `scripts/`. Universe: live in the sense
that the deploy script and the CI workflows run these on the deployed product's code; nothing here is itself
served. Read at commit `27694a89` on 2026-12-20: 138 files under `tools/gates/` (50 gate scripts, 32 proofs, 28
baselines), 13 under `tools/deploy/`, 16 workflows.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | each folder's job, the CI jobs, the workflows, what runs where |
| [objects/](objects/_index.md) | cards: the gate (with its proof and baseline), the deploy |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X": which gate reads it |
| [effects/gates.md](effects/gates.md) | generated: every gate with its own first line |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| asking which gate reads the thing you are changing | [effects/CONTEXT.md](effects/CONTEXT.md) | the gate's own header |
| adding or changing a gate | [gate](objects/gate.md) | the card's Hits |
| deploying, or changing the deploy | [deploy](objects/deploy.md) | the card's Hits |
| looking for a gate by name | [effects/gates.md](effects/gates.md) | its line |
