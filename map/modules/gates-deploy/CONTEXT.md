# gates-deploy: how to walk it

One job: say which folder does what, and where each thing runs.

## The folders

| Folder | Files | What |
|---|---|---|
| `tools/gates/` | 138 | the gates, their proofs and baselines, and `run-all.sh`, the one table of them; see [gate](objects/gate.md) and the generated [list](effects/gates.md) |
| `tools/deploy/` | 13 | `deploy.sh`, `rollback.sh`, `sync.py` (the exact copy of HEAD), `verify.mjs` (live equals HEAD), and their tests; see [deploy](objects/deploy.md) |
| `tools/evals/` | 46 | the evals orchestrator: collectors under `collect/`, each indicator judged against `baselines/`, exit 1 on any breach (`tools/evals/run.mjs:2-9`); three of its collectors are also bundled into the [watcher](../watch/AGENTS.md) |
| `tools/live-proof/` | 185 | drives the DEPLOYED Worker on a `qa-*` venue and validates each answer against a contract file: 105 contracts, 64 probes; a row is proven only live (`tools/live-proof/run.mjs:5-8`, `:14-15`) |
| `tools/live-checks/` | 8 | checks against the deployed service; `health.sh` is the box-side copy of the watcher's rows |
| `tools/verify/` | 16 | one-file readers of an einfile image in several languages, and their gate |
| `tools/ci/` | 2 | a local QA hub and its seed, for CI |
| `tools/restore-drill/` | 2 | the weekly restore drill |
| `tools/seal-open/` | 5 | a Rust tool that opens a sealed backup |
| `.github/workflows/` | 16 | see below |
| `scripts/` | 81 | 70 loose scripts and a `prompts/` folder; the gate table calls `scripts/design_gate.py` and CI's header names `scripts/verify-hub.sh`; the rest were not traced to a caller |

## Where things run

| Where | What | Source |
|---|---|---|
| CI job `product` | `cargo test` per crate of the live product | `.github/workflows/ci.yml:31` |
| CI job `gates` | `sh tools/gates/run-all.sh --cargo`: every gate with its proof | `.github/workflows/ci.yml:129-162` |
| CI jobs `browser-units`, `learn-tools`, `wasm32`, `offline-writes`, `lean`, `supply-chain`, `legacy-crates` | named by their job keys | `.github/workflows/ci.yml:164-290` |
| the deploy, step 3 | `tools/gates/run-all.sh` and `cargo test --lib` in `workers/api`, on an exact copy of HEAD | `tools/deploy/deploy.sh:15-17` |
| the deploy, step 6 | `tools/deploy/verify.mjs`, then a browser probe on the QA hub | `tools/deploy/deploy.sh:22-24` |
| after the upload | `tools/gates/flows.sh`, the live browser gate, which `run-all.sh` skips | `tools/gates/run-all.sh:64-66` |

Other workflows, by their own `name:` lines: `key-flows`, `qa-nightly`, `evals-nightly` (scheduled),
`heartbeat-monitor` and `health-cron` (read the watcher), `release` (on a version tag), `safety-floor` (every
push), `mutations`, `kani`, `tamarin`, `es-bench-full`, `skill-security`, `visual` (manual, says "legacy stack"),
and two `academia` workflows. What each runs was not read beyond its name and trigger.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| "gate" | a script that exits non-zero on a broken rule | `scripts/design_gate.py`, one such script outside `tools/gates/` |
| `vocab.sh` and `vocabulary.sh` | two gates: the vocabulary is GENERATED; the clients SPEAK it | [vocab](../ui-lib/objects/vocab.md) |
| `tools/verify/` | readers of an einfile image | `tools/deploy/verify.mjs`, live equals HEAD; `store/verify.js`, the price proof |
| `flows.sh` | a live browser gate | `e2e/flows/`, the journeys it drives |
| `baseline` | a gate's recorded count that may only go down | `tools/evals/baselines/`, measured indicators |
| CI job `legacy-crates` | "Tested, not served to a venue: the std facade, the render engine, the native courier surface" (`.github/workflows/ci.yml:289`) | this map calls the engine and the courier crate leftover; the kernel crate it calls live, because the Worker links it (`workers/api/Cargo.toml:29`) |

## Check

`python3 -I map/_tools/links.py` exits 0. `python3 -I map/_tools/gates.py` rewrites the gate list.
