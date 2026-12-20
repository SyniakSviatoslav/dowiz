---
type: object
cluster: gates-deploy
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: tools/gates/run-all.sh
description: live - a gate: a script that refuses a broken rule, with a proof that it can fire and, often, a baseline that may only fall
---

# Gate

A gate: one rule about the tree, checked by a script whose exit code is the verdict.

## Why this shape

A gate whose alarm has never been heard measures nothing, so each `<name>.prove.sh` runs BEFORE its gate: it
breaks the rule in a scratch copy and demands red, then restores and demands green
(`tools/gates/run-all.sh:9-11`). A row is its exit code, and the last line the gate printed is shown beside it,
because "rc=0" alone has hidden a gate that counted nothing (`tools/gates/run-all.sh:13-15`). One table holds
them all so that a gate committed to the folder runs without editing a list: the loop takes every
`tools/gates/*.sh` (`tools/gates/run-all.sh:61-63`).

## Shape

- `tools/gates/<name>.sh`: the gate. 50 at this commit ([list](../effects/gates.md))
- `tools/gates/<name>.prove.sh`: its proof. 32 of the 50 have one
- `tools/gates/<name>.baseline`: a recorded count for a RATCHET gate: more than the baseline refuses, fewer asks
  for the baseline to be lowered in the same commit (the pattern in `tools/gates/file-size.sh:43-59`). 28 files
- `sh tools/gates/run-all.sh`: gates that need no compiler; `--cargo` adds `vocab`, `x86-check`, `reader-repro`
  and the `dowiz-hub-wasm` reader gate (`tools/gates/run-all.sh:4-5`)
- rows outside the loop: `unreached`, `design-gate`, `body-fields`, `icons`, the `e2e/gates/*.prove.mjs` proofs,
  `browser-units` (every `*.test.mjs` under `workers/api/public`), `evals-harness`
  (`tools/gates/run-all.sh:99-112`)
- skipped by the table and run elsewhere: `flows` (after a deploy), `lean` and `coverage` (their own CI jobs)

## Connected to

- **run by:** CI's `gates` job (`.github/workflows/ci.yml:161-162`); the [deploy](deploy.md), step 3
- **reads:** nearly every module; which gate reads what is in [effects/CONTEXT.md](../effects/CONTEXT.md)

## If you change this

- **Hits:** a new gate runs in CI and in every deploy from the commit it lands in, so it must pass on the whole
  tree at that commit. A gate that needs a tool the CI runner lacks refuses there (the workflow installs
  playwright, typescript, pyyaml and an advisory checkout for this reason, `.github/workflows/ci.yml:148-160`).
  Lowering a baseline is expected; raising one is the decision the ratchet exists to make visible. A row added
  to `run-all.sh` by hand must be added to no second list: CI and the deploy both call this one file.
- **Does not hit:** production, until the next deploy runs the table.

## Surfaces

| Surface | Role |
|---|---|
| CI | job `gates` |
| the deploy | step 3 |
| a developer's box | `sh tools/gates/run-all.sh` |

## See

- Source: [run-all.sh](../../../../tools/gates/run-all.sh)
