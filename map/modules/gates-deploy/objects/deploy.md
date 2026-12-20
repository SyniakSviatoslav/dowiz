---
type: object
cluster: gates-deploy
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: tools/deploy/deploy.sh
description: live - the deploy: main's HEAD copied exactly, gated, uploaded, and the live code proved to be that commit; a rollback is a person's decision
---

# Deploy

The deploy: one script that puts the Worker `dowiz-api` and its assets into production from the branch `main`.

## Why this shape

An earlier deploy ran in the working tree, so uncommitted merges shipped, and nobody checked that the live code
was the commit. Each step closes one of those (`tools/deploy/deploy.sh:8-10`). It does not roll back by itself: a
rollback is a production write a person decides (`tools/deploy/deploy.sh:24`).

## Shape

Six steps (`tools/deploy/deploy.sh:11-24`):

1. REFUSE: HEAD must be the branch `main` and the tracked tree must equal HEAD
   (`tools/deploy/deploy.sh:62-67`)
2. COPY: a work folder made exactly HEAD's tree by `tools/deploy/sync.py`; everything after runs in the copy
3. GATES: `tools/gates/run-all.sh` and `cargo test --lib` in `workers/api`, on the copy
4. PREVIOUS: the version serving 100 % is recorded before the upload, so the rollback command can be printed
5. UPLOAD: `wrangler deploy` with the commit compiled into the wasm (`workers/api/src/version.rs`); the built
   wasm must contain the commit
6. VERIFY: `tools/deploy/verify.mjs`: `/api/version` equals HEAD and three console files are byte-equal to HEAD;
   then a browser probe on the QA hub

- modes: `--dry-run` (everything except the upload), `--verify` (step 6 only) (`tools/deploy/deploy.sh:4-6`)
- exit codes name the refusal: 10 not main, 11 dirty tree, 12 copy, 13 manifest unreadable, 14 no reader past an
  id-scheme flip, 15 `tablet.wasm` is not its source, 20 gates, 21 tests, 30 no previous version, 31 upload, 32
  wasm lacks the commit, 40 live differs from HEAD, 41 and 42 the probes (`tools/deploy/deploy.sh:28-29`)
- `tools/deploy/rollback.sh <version-id>`: first rewrites and pins every venue's stored images to the format the
  older Worker can read, then switches (`tools/deploy/rollback.sh:1-10`)

## Connected to

- **runs:** [gate](gate.md)s; the e2e probes (`e2e/kit-regression/_probe_crud.mjs`)
- **checks:** [kitchen-tablet](../../ui-room/objects/kitchen-tablet.md)'s committed wasm against its sources
- **deploys:** `workers/api` and `workers/api/public` only. It does not deploy the
  [watcher](../../watch/AGENTS.md).

## If you change this

- **Hits:** every later release. The script's tests (`tools/deploy/test.sh`, `rollback.test.sh`, the `atk4-*`
  tests) stub every external through the `DEPLOY_*` overrides. A new stored format needs a rollback story here:
  an older Worker refuses images it cannot read ([image-format](../../einfile/objects/image-format.md)).
- **Does not hit:** CI, which runs the gates but never deploys.

## Surfaces

| Surface | Role |
|---|---|
| the operator's box | runs it |
| production | the Worker version and assets |

## See

- Source: [deploy.sh](../../../../tools/deploy/deploy.sh), [rollback.sh](../../../../tools/deploy/rollback.sh)
