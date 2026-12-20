# documents: what is here

The module is "every tracked file no other module's prefix owns" (`map/_tools/consumers.py`, `MODULES`).

## Root files that live tooling reads

Not deployed themselves, but a change here changes a live build or turns a gate red.

| File | Read by | Effect of a change |
|---|---|---|
| `rust-toolchain.toml` | `crates/dowiz-hub-wasm/tablet.sh`, `crates/dowiz-canvas/build.sh`, `crates/dowiz-hub-wasm/gate.sh`, `tools/gates/reader-repro.sh`, `tools/gates/x86-check.sh`; CI pins the same version in its own `env` (`.github/workflows/ci.yml:25`) | the committed wasm files must be rebuilt with the new compiler ([kitchen-tablet](../ui-room/objects/kitchen-tablet.md), [canvas-board](../ui-room/objects/canvas-board.md)); the version is written in two places |
| `deny.toml` | CI's `supply-chain` job, `cargo deny` on `dowiz-core` (`.github/workflows/ci.yml:276-287`) | which crates and licences are refused |
| `AGENTS.md`, `CLAUDE.md`, `DECISIONS.md`, `CONTEXT-INDEX.md` | `tools/gates/paths.sh:36` | a backticked path that does not exist turns the gate red; the root `AGENTS.md` carries this map's one routing row |
| `.cargo/config.toml` | every cargo build run from the root's subfolders that inherit it | linker flags for the host |
| `clippy.toml`, `rustfmt.toml` | lint and format runs | style only |
| `wrangler.toml` | nothing in the tree | names a Pages project whose output is `web/`; see [web](../web/CONTEXT.md) |
| `.gitleaks.toml`, `.gitleaksignore` | a secret scanner, when someone runs it | no workflow in `ci.yml` was found running it |

## The other root files, by kind

| Kind | Examples | Count, about |
|---|---|---|
| catalog and stance | `README.md`, `MANIFESTO.md`, `PRODUCT.md`, `CONVENTIONS.md`, `SECURITY.md`, `CONTRIBUTING.md`, `LICENSE`, `NOTICE`, `TRADEMARK.md` | 14 |
| memory and indexes for agents | `MEMORY.md` (1,116 non-empty lines), `MEMORY-MAP.md`, `CONTEXT-INDEX.md` (its own header says updated 2026-07-22), `TOOLING-REGISTRY.md` | 4 |
| dated reports and plans | `MASTER-ROADMAP-MVP-2026-07-12.md`, three `DeliveryOS-*.md` files, `DEPLOYMENT-FIXES.md`, two quantization reports, an audit JSON | 10 |
| logs and captured output | `srv-log.txt`, `srv-err.txt`, `srv-out.txt`, `server-log.txt`, `vite-out.txt`, `vite-err.txt`, `lint-errors.txt`, `lint-errors2.txt` | 8 |
| stray code and data | `expanded-types.ts` (counted in [loose-ts](../loose-ts/AGENTS.md)), `eval_runs.py`, `metrics.py`, `openrouter_judge.py`, `hydra-llm-loop.sh`, `dev-hub.html`, `index.html`, `entities.json`, a logo image, a menu PDF | 12 |
| settings for removed or outside tools | `docker-compose.dev.yml`, `.dockerignore`, `.env.example`, `.mcp.json`, `mempalace.yaml`, `skills-lock.json`, `requirements.txt` | 8 |

The kinds were assigned from file names; the files were not opened, except the heads of `CONTEXT-INDEX.md` and
`.cargo/config.toml`. The logs and captured output carry names of tools (`vite`) the root `CLAUDE.md` says were
removed.

## The small folders

| Folder | Files | Last change | What |
|---|---|---|---|
| `compliance/` | 15 | 2026-10-10 | privacy and compliance records: a register of processing, a data map, consent records, subprocessors, policies, contracts, impact assessments. By its README, the single source of truth for compliance. Not compared with `tools/gates/personal-data.sh` in this audit |
| `audit/` | 20 | 2026-10-10 | findings, a matrix and Python check scripts from an earlier audit |
| `audit-sentinel/` | 14 | 2026-10-28 | a TypeScript audit agent with its own package and two workflow files of its own |
| `marketing/promo-30s/` | 23 | 2026-10-31 | a short promotional video's sources and fonts |
| `eval-layer/` | 8 | 2026-09-06 | Python scripts for judging model runs; three compiled `.pyc` files are tracked |
| `assets/`, `design/` | 5, 2 | | reference images; one venue's menu as JSON and a prompt |
| `examples/`, `bindings/` | 3, 2 | 2026-11-02 | examples of reading an einfile image in three languages; a Python binding ([einfile](../einfile/AGENTS.md)) |
| `analytics/`, `metric-core/`, `load/`, `tests/` | 3, 2, 1, 4 | 2026-09-06 | single scripts; `tests/` holds three TypeScript tests and one Rust file |
| `.cloudflare/` | 1 | 2026-09-06 | one settings file |

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `tests/` at the root | four stray files | each crate's own `tests/`; `e2e/tests/` |
| `audit/` | an old audit's scripts | `docs/audit/`, written audits |
| `index.html` at the root | a stray page | `workers/api/public/store/index.html`, the storefront |
| `wrangler.toml` at the root | a Pages manifest | `workers/api/wrangler.toml`, the product's Worker |
| `MEMORY.md` | an agent's running notes | this map, which is checked against the code |
