# agent-config: module map

One module map of the [general map](../../AGENTS.md). Configuration and process files for coding agents and
tools: `.claude/`, `.agents/`, `.opencode/`, `.specify/`, `.impeccable/`, `.review/`, `loops/`, `agent/`,
`openspec/` and `specs/`. Universe: leftover with respect to the product: none of it is built, tested as product
code, or deployed. It does change how an agent behaves in this repository. Read at commit `27694a89` on
2026-12-20: 736 files, last changed 2026-10-10.

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | each folder, what reads it, and what this map did not read |

No cards and no effects index: a leftover module gets its nouns in a table.

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| an agent starting work here | the repo root's `AGENTS.md` and `CLAUDE.md`, then the [general map](../../AGENTS.md) | |
| changing a hook or a skill | [CONTEXT.md](CONTEXT.md) | the workflow that scans them |
