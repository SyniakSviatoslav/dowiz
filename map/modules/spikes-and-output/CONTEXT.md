# spikes-and-output: what it is and why it is a ghost

## Why ghost

- No gate, workflow step in `ci.yml`, or deploy step names these folders.
- `spikes/README.md` itself says spike code is throwaway and never merge-able product code.
- The screenshots and reports describe a product build older than the removed stack: the report in
  `dogfood-output/` is dated 2026-06-18 and tests routes (`/admin`, `/s/demo`) that the current Worker's host
  rule does not serve that way (`workers/api/src/lib.rs:246-276`).

## Nouns by folder

| Folder | Files | What |
|---|---|---|
| `spikes/living-knowledge/` | 21 | an experiment in ranking and ingesting knowledge; six of its scripts name `lib/` paths by text, their own folders ([modules](../../effects/modules.md), section `ui-lib`) |
| `spikes/stage3-queue/` | 16 | an experiment with a queue |
| `temp/` | 3 | two SQL files and a script that extracts SQL; the product has no SQL (`tools/gates/no-sql.sh`) |
| `rebuild/` | 1 | one shell script |
| `bebop2/delivery-domain/` | 1 | one design document; the protocol itself lives outside this repository ([mesh-adapter](../mesh-adapter/CONTEXT.md)) |
| `public/` | 1 | only a `.gitignore` |
| `qa-shots/`, `qa-onboarding-shots/` | 35, 25 | screenshots of an earlier storefront, console and an onboarding wizard |
| `dogfood-output/` | 32 | 31 screenshots and one exploratory test report |
| `playwright-report/` | 1 | one generated HTML report |

Read from folder listings, `spikes/README.md` and the report's head.

## What still names them

Nothing live was found. Whether `no-sql.sh` exempts `temp/` or simply does not scan it was not read.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `public/` at the root | an empty folder | `workers/api/public/`, every deployed asset |
| `bebop2/` | one document | `bebop-lang/`, the language ([bebop-lang](../bebop-lang/AGENTS.md)) |
| `qa-*` folders | old screenshots | `qa-*` venues, the QA hubs the live gates drive ([flow-run](../e2e/objects/flow-run.md)) |
| `playwright-report/` | a stale report | the e2e journeys' own output folders, which are not tracked |
