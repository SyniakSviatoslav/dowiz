---
type: object
cluster: e2e
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: e2e/flows/lib.mjs
description: live - one run of the flows gate: a tagged pass of every role's journey on a QA venue, which cleans up after itself
---

# Flow run

A flow run: one pass of the flows over a deployed build, carrying its own tag and its own list of what to put
back.

## Why this shape

Every flow places orders and edits a dish, so the run refuses any venue whose name does not begin `qa-`
(`e2e/flows/lib.mjs:6-7`, `:22`). Everything a run creates carries its `RUN` tag in its name, which is what the
cleanup's final sweep looks for (`e2e/flows/lib.mjs:24-27`). State shared by the flows is mirrored to disk after
every write, because what must be put back outlives the run (`e2e/flows/lib.mjs:42-45`).

## Shape

- `HOST` (from `FLOWS_HOST`), `LOC` (from `FLOWS_LOC` or the host's first label), `PREFIX = 'FLOWS-'`, `RUN`,
  `OUT` (`e2e/flows/lib.mjs:18-28`)
- credentials are read from a file outside the tree and never printed (`e2e/flows/lib.mjs:31-32`)
- `Fail`: the first broken assertion ends a flow with its reason (`e2e/flows/lib.mjs:39-40`)
- the runner: `e2e/flows/run.mjs`; a subset with `FLOWS_ONLY`, and F4 always runs; `FLOWS_LOCAL` serves the UI's
  scripts and stylesheets from a local tree (`e2e/flows/run.mjs:4-7`)
- last line `flows: F1 ok F2 ok ...` or `flows: FAIL F<n> :: <reason>`; exit 0, 1, or 3 when the browser could
  not launch (`e2e/flows/run.mjs:14-16`)
- the wrapper `tools/gates/flows.sh` runs it through the box's compute slot, one browser at a time

## Connected to

- **run by:** the [deploy](../../gates-deploy/objects/deploy.md) after the upload; the gate table skips it
  (`tools/gates/run-all.sh:64-66`); `tools/live-proof/run.mjs` reuses its host and tag
- **drives:** the storefront, the console, the courier app, the room: by element ids and visible text

## If you change this

- **Hits:** a changed element id or step order in any app breaks the flow that drives it, and the break shows
  only after a deploy, against the live build. A run that dies leaves orders in the QA venue until the next run's
  F4 sweeps names starting `FLOWS-`. Loosening the `qa-` refusal would let the flows write to a real venue.
- **Does not hit:** production venues, by the refusal above.

## Surfaces

| Surface | Role |
|---|---|
| the QA venue on the deployed Worker | what is driven |
| `gates-deploy` | `flows.sh`, the deploy |

## See

- Source: [lib.mjs](../../../../e2e/flows/lib.mjs), [run.mjs](../../../../e2e/flows/run.mjs)
