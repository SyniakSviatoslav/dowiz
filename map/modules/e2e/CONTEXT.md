# e2e: how to walk it

One job: say which folder under `e2e/` still runs, and what the flows are.

## Folders

"Named by" counts the files under `.github/workflows`, `tools/gates`, `tools/deploy`, `tools/evals`,
`tools/live-proof` and `workers/watch` that name the folder; last change is the folder's last commit date.

| Folder | Files | Last change | Named by | Universe | What |
|---|---|---|---|---|---|
| `flows/` | 16 `.mjs` | 2026-11-20 | 27 | live | the flows gate: see below and [flow-run](objects/flow-run.md) |
| `kit-regression/` | 25 | 2026-10-09 | 4 | live | real-browser checks of every app at phone size (CSP violations, applied CSS rules, console errors, sideways scroll: `e2e/kit-regression/README.md:26-37`), and the probes the deploy runs (`_probe_crud.mjs`, `_retry-fetch.mjs`). Despite the name it covers all apps |
| `gates/` | 4 `.mjs` | 2026-10-08 | 1 | live | live audits and their proofs: `conservation.mjs` (does the register add up) and `recipes.mjs`; the proofs run in the gate table (`tools/gates/run-all.sh:106`) |
| `walk/` | 23 `.mjs` | 2026-09-27 | 4 | live | live-walk helpers and walks: one browser, every console error, failed request and CSP violation per screen |
| `tz/` | 4 `.mjs` | 2026-10-16 | 0 | not established | time-zone checks; no caller found |
| `qa-staging/` | 10 `.mjs` | 2026-10-10 | 0 | not established | no caller found |
| `tests/` | 135 `.ts` | 2026-10-10 | 2, the `visual` workflow | leftover | a TypeScript spec suite (`e2e/tests/admin/*.spec.ts` and others) |
| `helpers/`, `driver/`, `rites/`, `lifecycle-e2e/`, `visual/` | 8, 2, 2, 7, 5 | 2026-09-06 to 2026-10-10 | 0 or 1 | leftover | support for the TypeScript suite |
| `personas/` | 23 `.json` | 2026-09-06 | 0 | leftover | persona data |
| `journeys/`, `chaos/`, `findings/`, `evals/`, `archive/` and three `.md` files | few | | 0 | not established | notes and single scripts |

"Leftover" here rests on the caller count and on `.github/workflows/visual.yml` naming itself "legacy stack,
manual"; none of the TypeScript suite was run.

## The flows

One real browser at a time against the QA venue, every step asserted on the page AND through the API; a flow is
OK or it FAILED, and a flow that did not run because an earlier one failed is a FAIL
(`e2e/flows/run.mjs:1-12`).

| Flow | File | What |
|---|---|---|
| F1 customer | `e2e/flows/f1-customer.mjs` | the storefront: menu, two dishes into the cart, checkout as pickup paying cash, the status page |
| F2 owner | `e2e/flows/f2-owner.mjs` | the console: sign in, the order F1 placed is on the board, accept it, rename a dish |
| F3 courier | `e2e/flows/f3-courier.mjs` | the courier app on a delivery order |
| F4 cleanup | `e2e/flows/f4-cleanup.mjs` | API only, ALWAYS runs: closes every order this or an earlier crashed run left |
| F5 to F9 cycle | `e2e/flows/f5-cycle.mjs`, `f7-couriers.mjs`, `f8-room.mjs`, `f9-owner.mjs` | the order cycle with every role in its own screen; in-venue: floor plan, till, room |
| F10 failures | `e2e/flows/f10-failures.mjs` | failure paths |
| F11 stock | `e2e/flows/f11-stock.mjs` | stock |
| F12 offline kitchen | `e2e/flows/f12-offline-kitchen.mjs` | the kitchen's order rail offline ([kitchen-tablet](../ui-room/objects/kitchen-tablet.md)) |

F10 and F11 were named from their file names; their headers were not read.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `kit-regression/` | browser checks for every app, and the deploy's probes | `ui-kit`, one app |
| `e2e/gates/` | live audits | `tools/gates/`, the gate table |
| "F8" | flow 8, in-venue (`f8-room.mjs`) | "F8, the conservation audit" in `e2e/gates/conservation.mjs:1`; gates named `F1`..`F37` in `tools/gates/` headers: three numberings |
| `e2e/evals/` | one file here | `tools/evals/`, the orchestrator |

## Check

`python3 -I map/_tools/links.py` exits 0.
