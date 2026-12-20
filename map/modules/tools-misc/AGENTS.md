# tools-misc: module map

One module map of the [general map](../../AGENTS.md). Everything under `tools/` that is not gates, deploy,
evals, live checks or the vocabulary generator: about twenty small tool folders and a dozen loose files.
Universe: leftover as a whole, because none of it is deployed code of the product; but four folders are INPUTS
to live gates, and one manifest describes a third Worker whose deployment is not established. See
[CONTEXT.md](CONTEXT.md). Read at commit `27694a89` on 2026-12-20: 180 files.

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | each folder with what it is and whether a live gate reads it |

No cards and no effects index: a leftover module gets its nouns in a table.

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing `tools/learn/`, `tools/deps/`, `tools/integrations/` or `tools/eqc-rs/` | [CONTEXT.md](CONTEXT.md), "Read by live gates" | the gate or crate named |
| looking for the gates, the deploy or the evals | [gates-deploy](../gates-deploy/AGENTS.md) | |
| looking for the vocabulary generator | [ui-lib](../ui-lib/AGENTS.md) | `tools/gen-vocab` |
