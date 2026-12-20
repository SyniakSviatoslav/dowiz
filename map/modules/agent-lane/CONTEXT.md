# agent-lane: what it is and why it is leftover

## Why leftover

- The Worker's manifest links none of the five (`workers/api/Cargo.toml:29-36`).
- No job in `.github/workflows/ci.yml` tests them. `agent-governance-wasm` has a path dependency that points
  OUTSIDE this repository, so it cannot build from this tree alone; `llm-adapters` has an optional one
  (`llm-adapters/Cargo.toml:18`).

## Nouns

| Noun | Where | What |
|---|---|---|
| the facade | `agent-facade/src/lib.rs` | by its header, the ONLY crate of the five that imports the kernel; it re-exports the model and tool ports and owns one concrete tool |
| the agent loop | `agent-loop/src/` | a bounded plan, act, observe executor; imports only the facade and the model adapters, so it cannot name kernel mutation |
| the agent bridge | `agent-adapters/src/` | an MCP-server bridge over JSON-RPC 2.0; a fuel limit behind a feature |
| model backends | `llm-adapters/src/` | adapters for three kinds of model server over one HTTP transport |
| the governance binding | `agent-governance-wasm/src/lib.rs` | one file: a wasm host around kernels from outside the tree; by its header it replaced deleted TypeScript (see [loose-ts](../loose-ts/AGENTS.md), `agent-governance/`) |

Read from manifests and `lib.rs` headers; the source files were not read.

## The compile firewall

`agent-loop` depends on `agent-facade` and `llm-adapters` only (`agent-loop/Cargo.toml`); `agent-facade` depends
on `dowiz-kernel`. But `agent-adapters` and `llm-adapters` each also depend on `dowiz-kernel` directly (their
manifests), so "only the facade imports the kernel" holds for the loop's own imports, not for every crate here.
Read from the manifests' path dependencies; not compiled.

## What still touches them

- 31 files here name `dowiz_kernel` ([modules](../../effects/modules.md), section `kernel`): a change to the
  kernel's `ports::agent` or `ports::llm` surface breaks them, and nothing in CI shows it
- 15 files of `dowiz-core` name these crates in text (the ports' comments)

## Names that mislead

| Name | Here | Also |
|---|---|---|
| "agent" | a model-driven executor | `.claude/agents/`, `docs/agents/`, `agent/` in [agent-config](../agent-config/AGENTS.md): instructions for coding agents |
| MCP bridge | `agent-adapters` | `/api/mcp` in the Worker and `lib/mcp.js`, the deployed MCP surface |
