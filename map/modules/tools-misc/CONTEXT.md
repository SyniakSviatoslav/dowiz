# tools-misc: what is here

The module is "what no other module's prefix claims under `tools/`" (`map/_tools/consumers.py`, `MODULES`). It is
a grouping by the tool, not a design in the tree.

## Read by live gates

These are not deployed, but a gate or a live crate's tests read them, so a change here can turn CI or a deploy
red.

| Folder | Files | Read by | What |
|---|---|---|---|
| `tools/learn/` | 24 | `tools/gates/learn.sh`; CI's `learn-tools` job | the lesson compiler (`build-lessons.mjs`), the recorder and publisher of lesson videos; see [lesson](../ui-platform/objects/lesson.md) |
| `tools/deps/` | 4 | `tools/gates/deps-audit.sh` | the advisory reader and its dated ignore list (`tools/deps/audit-ignore.txt`) |
| `tools/integrations/` | 1 | `tools/gates/integration-matrix.sh` | `matrix.json`: every link between two systems with its status |
| `tools/eqc-rs/` | 11 | a dev-dependency of `dowiz-core` and of the kernel (`crates/dowiz-core/Cargo.toml:42`, `kernel/Cargo.toml:231`) | the equation compiler; test-only in both, outside the shipped build |
| `tools/platform/` | 1 | nobody in the tree; a person runs it | `attach-host.sh`: attaches a venue's hostname to the Worker, or sets up the bucket for the published menu |

## Not read by anything found

| Folder or file | Files | Last change | What, from its head |
|---|---|---|---|
| `tools/telemetry/` | 48 | 2026-10-31 | a telemetry stream to a chat channel and a local ledger; the root `CLAUDE.md` calls its CI job the always-green one; not checked whether `ci.yml` still has that job |
| `tools/eslint-plugin-local/` | 13 | 2026-09-06 | lint rules with `.tsx` fixtures, from the removed TypeScript frontend |
| `tools/ops-alert/` | 12 | 2026-09-06 | a Rust tool; not read |
| `tools/skillspector-rs/` | 8 | 2026-09-06 | a Rust tool that inspects agent skills; a workflow named `skill-security` exists |
| `tools/shell-spike/` | 7 | 2026-09-06 | a Rust spike that links the engine |
| `tools/nfc-pod-codec/`, `tools/nfc-pod-flipper/` | 6, 5 | 2026-09-06 | proof-of-delivery over NFC: a codec and a device app |
| `tools/async-spool/`, `tools/ci-truth/`, `tools/deep-clean/`, `tools/loop-signals/` | 5, 5, 4, 5 | 2026-09-06 to 2026-11-10 | small Rust or shell tools for the box and for agents |
| `tools/eqc/` | 5 | 2026-09-06 | the earlier equation compiler |
| `tools/recipes/` | 2 | 2026-09-24 | sample recipe CSV files |
| `tools/health-gate.mjs`, `tools/kernel-check.sh`, `tools/verify-scope.sh` | | | single scripts |
| `tools/research-*.sh`, `tools/research_*.py`, `tools/academia_*`, `tools/upload_academia.py` | | | scripts for collecting research papers |

"Not read by anything found" means: not named in `tools/gates/`, `tools/deploy/` or `.github/workflows/ci.yml`.
The other 15 workflows were searched only for five of these names.

## A third Worker manifest

`tools/wrangler.toml` describes a Worker named `academia-mesh` whose entry is `tools/academia_worker.js`, with an
R2 bucket and a cron trigger. It shares nothing with `dowiz-api`. Whether it is deployed is NOT established from
the tree. Two workflows carry `academia` in their names.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `tools/wrangler.toml` | the research Worker's manifest | `workers/api/wrangler.toml`, the product's |
| `tools/platform/` | one shell script | `workers/api/public/platform/`, the front door |
| `tools/verify-scope.sh` | a single script | `tools/verify/`, the image readers, in [gates-deploy](../gates-deploy/AGENTS.md) |
| `tools/eqc` and `tools/eqc-rs` | two compilers of the same idea | only `eqc-rs` is a dependency of anything |
