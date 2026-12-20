# agent-lane: module map

One module map of the [general map](../../AGENTS.md). Five crates for running a language-model agent beside the
kernel: `agent-facade/`, `agent-loop/`, `agent-adapters/`, `llm-adapters/` and `agent-governance-wasm/`.
Universe: leftover. The deployed product's assistant, voice and MCP features are in the Worker, not here. Read at
commit `27694a89` on 2026-12-20: 52 files; last changed 2026-10-31 (the wasm crate 2026-09-06).

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | why they are leftover, their nouns, the compile firewall between them |

No cards and no effects index: a leftover module gets its nouns in a table.

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing the owner's AI, the assistant, voice or MCP in the product | [worker-api](../worker-api/CONTEXT.md), the cluster table | the Worker's services |
| changing the kernel's agent ports | [CONTEXT.md](CONTEXT.md) | these crates build against them |
