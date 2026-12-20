# agent-config: what is here

## Why leftover

No file here is compiled into the Worker, served as an asset, or run by `tools/deploy/deploy.sh` or
`tools/gates/run-all.sh`. One workflow scans two of the folders (`.github/workflows/skill-security.yml:12-13`).

## Nouns by folder

| Folder | Files | What |
|---|---|---|
| `.claude/skills/` | 326 | skills for one coding agent |
| `.claude/commands/` | 21 | slash commands: audit, build, converge, incident, investigate and similar loops |
| `.claude/agents/` | 15 | sub-agent definitions |
| `.claude/hooks/` | 11 | shell hooks run around tool calls: guards on commands and paths, a loop detector, gates after an edit |
| `.claude/settings.json`, `.claude/CLAUDE.md` | 2 | which hooks run when; the agent operating rules the root `CLAUDE.md` points to |
| `.agents/skills/`, `.agents/rules/` | 303, 8 | skills and rules for another agent runner; 19 of its scripts name `lib/` paths by text ([modules](../../effects/modules.md), section `ui-lib`), which are their own folders, not the product's library (not checked file by file) |
| `.opencode/`, `.specify/`, `.impeccable/`, `.review/` | 3, 5, 1, 1 | settings and specs for four other tools |
| `loops/` | 21 | YAML definitions of work loops, with templates and reports |
| `agent/` | 3 | a change-manifest template and a classifier note |
| `openspec/`, `specs/` | 5, 2 | change proposals and a folder its README calls "a directory for test plans" |

Counts are from `git ls-files`. Only `.claude/settings.json`'s hook section and folder listings were read; no
skill, command or hook body was read, and whether each hook's target exists on a given machine was not checked
(the settings name absolute paths on the operator's box).

## What it touches

- an agent session in this repository: hooks can refuse a command or an edit before it runs
- nothing in the product

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `agent/` | three Markdown files about change manifests | the [agent-lane](../agent-lane/AGENTS.md) crates; `docs/agents/` |
| `specs/` | test plans | `openspec/specs/`; `docs/design/` specs |
| `.claude/CLAUDE.md` | agent operating rules | the root `CLAUDE.md`, build and architecture; both say which wins where |
| `loops/` | process definitions | `tools/loop-signals/`, a detector for an agent stuck in a loop |
