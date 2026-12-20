---
type: object
cluster: ui-lib
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/lib/vocab.js
description: live - `vocab.js`, the kernel's order statuses, transitions, kinds and currencies, generated for the browser
---

# Vocabulary

`vocab.js`: the kernel's closed sets as JavaScript constants, committed and generated, never edited by hand.

## Why this shape

Four hand copies of "which statuses are dead" existed in the browser and each lacked a member the kernel had.
A generator that links the kernel and calls it cannot miss a member (`workers/api/public/lib/vocab.js:3-27`).
Translations and colours are deliberately not here: those are human choices
(`workers/api/public/lib/vocab.js:29-34`).

## Shape

- `STATUSES`, `TERMINAL`, `REFUSED`, `ACTIVE`, `SCAFFOLD`, `NEXT`: `workers/api/public/lib/vocab.js:36`, `:43`,
  `:51`, `:57`, `:64`, `:71`
- `KINDS` (fulfilment), `CURRENCIES`, `DECIMALS`, `MONEY_SCALE_MICRO`: `workers/api/public/lib/vocab.js:87`, `:93`,
  `:98`, `:107`
- `isTerminal`, `isRefused`, `isActive`, `nextOf`, `canAdvance`: `workers/api/public/lib/vocab.js:110-117`
- generator: `tools/gen-vocab`, a Rust binary that path-depends on `dowiz-core`; sources named in the header are
  `crates/dowiz-core/src/order_machine.rs`, `crates/dowiz-core/src/money.rs`, `crates/dowiz-core/src/fulfilment.rs`

## Connected to

- **owned by:** `dowiz-core`: this file is its output
- **joins:** [browser-money](../../money-and-cart/objects/money/browser-money.md), which re-exports `CURRENCIES` and
  `DECIMALS` (`workers/api/public/lib/money.js:19`)
- **looks like but is not:** `tools/gates/vocabulary.sh`, which checks that each status has a word and a colour

## If you change this

- **Hits:** do not edit it. Change the kernel, then run the generator; `tools/gates/vocab.sh` regenerates and
  refuses a tree where the two differ, but only under `run-all.sh --cargo` (`tools/gates/run-all.sh:67-68`).
  A new status also needs a word and a colour per app (`tools/gates/vocabulary.sh`). Importers: 10 files outside
  the module by path, and every importer of `money.js` through it ([consumers](../effects/consumers.md)).
  A new importing page must list the file in its service worker shell (`tools/gates/sw-shell.sh`).
- **Does not hit:** the Worker: it reads the kernel directly.

## Surfaces

| Surface | Role |
|---|---|
| `ui-admin`, `ui-room`, `ui-store`, `ui-kit`, `ui-courier` | import it |
| `gates-deploy` | regenerates and compares |

## See

- Source: [vocab.js](../../../../workers/api/public/lib/vocab.js)
