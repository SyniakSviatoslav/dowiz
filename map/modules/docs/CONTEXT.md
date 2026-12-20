# docs: what is here

## Why leftover, and where it is not

Nothing under `docs/` is uploaded by the deploy. Two things make parts of it matter to the running product:

| Part | Why it matters | Evidence |
|---|---|---|
| `docs/learn/lessons/` and `docs/learn/anchors-*.txt` | the SOURCE of the lessons every app shows; compiled into `workers/api/public/learn/lessons.json` | `tools/learn/build-lessons.mjs:2-8`; `tools/gates/learn.sh:9-20` |
| `docs/operations.md` | the gate `ci-refs.sh` requires every secret a workflow reads to be named in it | the gate's header |

## Read by gates

Counted from the text of `tools/gates/*.sh`: `docs/learn` is named 13 times, `docs/research` and `docs/design` 5
each, `docs/operations.md`, `docs/FORMAT-EINFILE-v2.md`, `docs/measurements`, `docs/code-quality.md` and
`docs/STATUS-CODES.md` once or twice. Most of those are comments citing a document; the ones a gate actually
opens were not separated from the citations, except the two rows above.

## Subfolders

| Folder | Files | What |
|---|---|---|
| `docs/design/` | 574 | roadmaps, blueprints, specs; the root `CLAUDE.md` names `docs/design/ROADMAP-2026-09-22.md` as the current entry point and warns that others are historical |
| `docs/research/` | 154 | research notes, some with small benches in Rust and JavaScript |
| `docs/learn/` | 97 | lesson YAML and anchor lists: live data's source |
| `docs/red-team/` | 76 | attack write-ups |
| `docs/audit/` | 42 | audits |
| `docs/agents/`, `docs/operating-model/`, `docs/harness/` | 22, 16, 11 | how coding agents are to work here |
| `docs/adr/` | 19 | decision records |
| `docs/wiki/` | 16 | a guide per role, a glossary, FAQ: the product's manual in Markdown |
| `docs/phase4/`, `docs/phase5/`, `docs/formal/`, `docs/measurements/` | 8, 20, 12, 8 | phase notes; formal models; recorded measurements that the evals and live-proof runners append to |

Only `docs/README.md`'s head and the folder counts were read. No document under `docs/` was checked against the
code in this audit, and this map does not rest on any of them.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `docs/wiki/` | Markdown guides | `workers/api/public/wiki/`, the deployed lesson library |
| `docs/learn/` | lesson sources | `workers/api/public/learn/`, the compiled manifest; `tools/learn/`, the compiler |
| `docs/agents/` | rules for coding agents | the [agent-lane](../agent-lane/AGENTS.md) crates |
| `ROADMAP*.md`, `MASTER-*`, `GROUND-TRUTH-*` | several generations of plans | the root `CLAUDE.md` says which one is current |
