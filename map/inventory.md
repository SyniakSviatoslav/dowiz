# Inventory: every top-level area of the tracked tree

One job: say what each area is, whether it reaches production, and which universe it is in. No cards live here.

Read at commit `27694a89` on 2026-12-20 from `git ls-files` (8,085 tracked files, 68 top-level folders, 69 root
files). "Last" is `git log -1 --format=%cs -- <area>`. There is no root `Cargo.toml`: every crate stands alone and is
joined by path dependencies, so "linked" below means a path dependency read from a `Cargo.toml`.

## What is deployed, and the evidence

| Unit | Evidence |
|---|---|
| Worker `dowiz-api` | `workers/api/wrangler.toml:3`; uploaded by `tools/deploy/deploy.sh:168-170` (wrangler, run in a copy of HEAD) |
| its Rust | `workers/api/Cargo.toml:29` (kernel), `:32` (dowiz-hub), `:36` (dowiz-core); dowiz-hub links `einstore`, `einfile-sig-mldsa`, `einfile-log` (`crates/dowiz-hub/Cargo.toml:14`, `:46`, `:71`) |
| its assets | `workers/api/public/`, served by `[assets]` (`workers/api/wrangler.toml:111-112`); three committed wasm files are built from crates (see `ui-room`) |
| Worker `dowiz-watch` | `workers/watch/wrangler.toml:31`; deploy command in `docs/operations.md:84`; imports `tools/evals/collect/*` (`workers/watch/src/evals.js:18-21`) |
| Pages project `dowiz` | root `wrangler.toml:5` (`pages_build_output_dir = "web"`). Not established: whether that project still builds or serves anything. No CI job and no deploy script names `web/` |
| Worker `academia-mesh` | `tools/wrangler.toml:1`. Not established: whether it is deployed; `.cloudflare/config.toml` says "needs verification" |

Universe, for the whole tree:

- **live**: uploaded as one of the two Workers, linked into one, built into a committed asset of one, or a gate the
  deploy script or CI runs before an upload.
- **leftover**: tracked and still compiled, tested or imported by something, but on no path to an upload.
- **ghost**: named or filed, with no importer, builder or runner found by `git grep`.

## Live areas (each belongs to a module with its own map; the list is under Modules below)

| Area | Files | Last | What it is | Module |
|---|---|---|---|---|
| `workers/api/src` | 925 | 2026-11-24 | the Worker's Rust: 269 routes, the venue's Durable Object, services | `worker-api` (fourteen clusters inside, split by `_tools/consumers.py`) |
| `workers/api/public` | 668 | 2026-11-24 | six browser apps and their shared library | `ui-admin`, `ui-kit`, `ui-store`, `ui-room`, `ui-lib`, `ui-courier`, `ui-platform` |
| `workers/watch` | 11 | 2026-10-09 | the watcher Worker: probes, nightly evals, mail | `watch` |
| `crates/dowiz-core` | 338 | 2026-11-02 | the domain: order machine, money, tax, ports | `dowiz-core` |
| `kernel` | 321 | 2026-11-02 | facade crate that re-exports `dowiz-core` (`kernel/Cargo.toml:149`) plus maths | `kernel` |
| `crates/dowiz-hub` | 337 | 2026-11-10 | a venue's logs and images: catalogue, room, stock, consent | `dowiz-hub` |
| `crates/einstore`, `einfile-image`, `-kv`, `-log`, `-io`, `-crc`, `-sig-mldsa` | 217 | 2026-11-06 | the storage library the hub is built on | `einfile` |
| `crates/dowiz-hub-wasm` | 130 | 2026-11-03 | builds `tablet.wasm` and `verify.wasm` (`crates/dowiz-hub-wasm/tablet.sh:72`, `crates/dowiz-hub-wasm/verify.sh:52`); a deploy gate compares the digest (`tools/deploy/deploy.sh:91-93`) | `ui-room` |
| `crates/dowiz-canvas` | 32 | 2026-11-02 | builds `board.wasm` (`crates/dowiz-canvas/build.sh:42`) | `ui-room` |
| `tools/gen-vocab` | 7 | 2026-10-09 | writes `workers/api/public/lib/vocab.js` from `dowiz-core`; in CI's cache list (`.github/workflows/ci.yml:52`) | `ui-lib` |
| `tools/deploy` | 13 | 2026-11-05 | the deploy, rollback and verify scripts | `gates-deploy` |
| `tools/gates` | 138 | 2026-11-23 | the gates `run-all.sh` runs; the deploy runs them (`tools/deploy/deploy.sh:110`) | `gates-deploy` |
| `tools/evals` | 46 | 2026-11-08 | nightly indicators; the same code runs inside `dowiz-watch` | `gates-deploy` |
| `tools/live-proof`, `live-checks`, `verify`, `ci`, `restore-drill`, `seal-open` | 218 | 2026-11-08 | probes against the live hub, local QA hub, restore drill | `gates-deploy` |
| `e2e` | 276 | 2026-11-20 | browser and API flows; the deploy's CRUD probe is here (`tools/deploy/deploy.sh:51`) | `e2e` |
| `.github` | 22 | 2026-11-04 | 16 workflows; `ci.yml` tests each crate by `cd` | `gates-deploy` |
| `scripts` | 81 | 2026-11-02 | mixed: build and verify scripts beside research and loop helpers; read one by one, not as a unit | `gates-deploy` |

## Leftover areas

| Area | Files | Last | What it is, and why leftover |
|---|---|---|---|
| `crates/einfile-ffi`, `-reader`, `-sync`, `-log-kani`, `es-bench` | 76 | 2026-11-10 | library crates tested in CI (`.github/workflows/ci.yml:46`, `:69`, `.github/workflows/kani.yml:33`, `.github/workflows/es-bench-full.yml:45`) that nothing deployed links; listed under the `einfile` hub |
| `engine` | 55 | 2026-09-06 | physics render engine; links kernel; tested in CI (`.github/workflows/ci.yml:304`); no deployed importer |
| `apps/courier` | 13 | 2026-10-08 | Rust courier crate over `engine`; in CI's cache list (`.github/workflows/ci.yml:302`). The courier app that runs is `workers/api/public/courier/` |
| `wasm` | 10 | 2026-09-06 | wasm-bindgen bridge over engine and kernel, with a demo page |
| `web` | 54 | 2026-09-06 | Node shell over the kernel wasm; the Pages row above |
| `mesh-adapter` | 12 | 2026-10-31 | kernel as a driver of the bebop2 protocol; its path dependencies point outside this repository (`../bebop-repo/bebop2/...`) |
| `payment-adapters`, `intake-adapters`, `node` | 13 | 2026-10-31 | small crates over kernel; no importer |
| `agent-facade`, `agent-loop`, `agent-adapters`, `llm-adapters`, `agent-governance-wasm` | 52 | 2026-10-31 | the agent lane; `agent-governance-wasm` and `llm-adapters` have path dependencies outside this repository |
| `bebop-lang` | 1505 | 2026-11-02 | the Bebop language, its harness, benches and Lean proofs; CI runs the Lean job (`.github/workflows/ci.yml:257`). A project of its own inside this tree; it has its own `bebop-lang/AGENTS.md`. Two of its benches link `dowiz-core` |
| `tools/eqc-rs`, `tools/eqc` | 16 | 2026-09-06 | equation to Rust compiler; a dev-dependency of `dowiz-core` (`crates/dowiz-core/Cargo.toml:42`) |
| `tools/telemetry`, `ops-alert`, `async-spool`, `ci-truth`, `deep-clean`, `loop-signals`, `learn`, `deps`, `eslint-plugin-local`, `skillspector-rs`, `nfc-pod-codec`, `nfc-pod-flipper`, `shell-spike`, `platform`, `recipes`, `integrations` | 160 | 2026-11-10 | supporting tools; `tools/deps` and `tools/learn` are named in `ci.yml` (`:154`, `:190`); the rest have no CI or deploy reference |
| `tools/` root files, `tools/.wrangler` | 14 | 2026-09-06 | the `academia-mesh` Worker and research scripts; the Worker row above |
| `deploy` | 9 | 2026-10-01 | systemd units for a native `pgrust` and for deep-clean; the product no longer has a database server (`CLAUDE.md`, "the Cloudflare Worker in workers/api is the only server") |
| `docs` | 1181 | 2026-11-20 | design, research, operations. Factory material: `docs/operations.md` is current; roadmaps carry their own dates |
| `.claude`, `.agents`, `.opencode`, `.specify`, `.impeccable`, `.review`, `loops`, `agent`, `openspec`, `specs` | 739 | 2026-10-10 | agent and process configuration; two workflows scan `.claude` and `.agents` (`.github/workflows/skill-security.yml:12-13`) |
| `compliance`, `audit`, `audit-sentinel`, `marketing`, `design`, `assets`, `bindings`, `examples`, `analytics`, `metric-core`, `eval-layer`, `load`, `tests`, `.cargo`, `.cloudflare`, `docker` | 114 | 2026-11-02 | documents, one-off scripts and samples; none is built or run by CI or the deploy |
| root files | 69 | - | catalog (`AGENTS.md`, `CLAUDE.md`, `README.md`, `DECISIONS.md`, `MANIFESTO.md`), configuration (`rust-toolchain.toml`, `deny.toml`, `clippy.toml`, `wrangler.toml`), and dated reports and logs |

## Ghost areas

| Area | Files | Last | Why ghost |
|---|---|---|---|
| `arc`, `environment`, `geo`, `mode`, `offline`, `microphysics`, `agent-governance`, `webgl`, root `expanded-types.ts` | 17 | 2026-09-06 | loose TypeScript with no `package.json` and no importer; the same names live on as Rust modules in `engine/src/` |
| `packages` | 22 | 2026-10-31 | `packages/config`, `core`, `platform`: remains of the Node stack that `CLAUDE.md` says was removed; `.github/workflows/visual.yml:62` fails on purpose because that stack is absent |
| `spikes`, `temp`, `rebuild`, `bebop2`, `public` | 44 | 2026-09-06 | experiments, SQL for a database that is gone, one file each for the last three |
| `qa-shots`, `qa-onboarding-shots`, `dogfood-output`, `playwright-report` | 93 | 2026-10-10 | captured output of past runs |
| root `*.txt` logs, `lint-errors*.txt`, `srv-*.txt`, `vite-*.txt`, `index.html`, `dev-hub.html` | 10 | - | output and pages of the removed stack |

## Modules

A module is a crate, a Worker, a browser app or a top-level package; each gets a map under `modules/<name>/`. Small
areas of one kind are grouped into one module, and the grouping is a choice of this inventory, named here:

- **Live, 16:** `worker-api` (`workers/api` without `public/`), `dowiz-hub`, `dowiz-core`, `kernel`, `einfile` (the
  ten `einfile-*` crates, `einstore` and `es-bench` as one family), `ui-lib` (with `tools/gen-vocab`), `ui-admin`,
  `ui-store`, `ui-room` (with `dowiz-hub-wasm` and `dowiz-canvas`, which exist to build its wasm), `ui-kit`,
  `ui-courier`, `ui-platform` (with `wiki/` and `learn/`), `watch`, `gates-deploy` (`tools/deploy`, `gates`, `evals`,
  `live-proof`, `live-checks`, `verify`, `ci`, `restore-drill`, `seal-open`, `.github`, `scripts`), `e2e`, and
  `money-and-cart`, a view across four of the others that owns no folder.
- **Leftover, 13:** `engine`, `apps-courier`, `wasm`, `web`, `mesh-adapter`, `adapters` (`payment-adapters`,
  `intake-adapters`, `node`), `agent-lane` (the five agent crates), `bebop-lang`, `tools-misc` (every other folder of
  `tools/`), `deploy-units` (`deploy/`, `docker/`), `docs`, `agent-config` (the dot-folders, `loops`, `agent`,
  `openspec`, `specs`), `documents` (the remaining document and script folders and the root files).
- **Ghost, 3:** `loose-ts`, `packages`, `spikes-and-output`.

32 modules in all.

## Not established

- Dates are commit dates of this branch's history; several areas share 2026-09-06, which reads as one import commit,
  not as the day each was last worked on.
- "No importer" for leftover and ghost areas is a `git grep` for path and crate names over tracked files. Nothing
  outside this repository was searched; the sibling checkouts that `mesh-adapter` and `llm-adapters` point at were
  not opened.
- `scripts/` (81 files) was sampled, not read: it is filed under `gates-deploy` because `tools/gates/run-all.sh:100`
  and `tools/ci/local-qa-hub.sh:73` call into it, and most of it is not gates.

## Check

Counts add to the tree: `git ls-files | wc -l` is 8,085 plus the files this map adds. Every cited `path:line` opens.
