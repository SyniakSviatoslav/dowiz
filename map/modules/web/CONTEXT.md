# web: what it is and why it is leftover

## Why leftover

- The Worker's assets directory is `workers/api/public` (`workers/api/wrangler.toml:111-112`); `web/` is outside
  it.
- No workflow under `.github/workflows`, the gate table or the deploy script names `web/` (searched for the
  path in those files).
- Last commit touching `web/`: 2026-09-06.
- NOT ESTABLISHED, and it could change this module's universe: the repo root's `wrangler.toml` describes a Pages
  project named `dowiz` whose build output directory is `web` (its three lines). If that project exists and is
  published, this folder is served somewhere and is live. Nothing in the tree deploys it (no script or workflow
  runs a Pages deploy for it), and the account was not asked.

## Nouns

| Noun | Where | What |
|---|---|---|
| the field UI | `web/src/app.mjs`, `web/index.html` | by its `README.md`: geo progress, spectral drift and the order FSM's signature, all computed in the kernel's wasm; "this shell only renders" (`web/package.json`) |
| kernel client | `web/src/lib/kernel/` | loads the wasm glue that `scripts/build-kernel-wasm.sh` emits (named in the root `CLAUDE.md`) |
| a venue page | `web/sushi-durres/` | two HTML files for one venue: a page and an offline page |
| leftovers of a site generator | `web/.astro/`, four `.svelte` files | generated type files and components; no build config for them was looked for |
| its own service worker and manifest | `web/sw.js`, `web/manifest.json` | separate from the deployed apps' |

Read from `README.md`, `package.json` and file names; the 38 source files were not read.

## What still touches it

- depends on: the kernel's wasm exports named in its README (`geo_progress_flat_js`, `spectral_flat_js`,
  `fsm_graph_report_js`); a renamed export breaks it, and nothing in CI would say so
- 15 of its files name `lib/` paths of the browser library by text ([modules](../../effects/modules.md), section
  `ui-lib`); whether those are imports of the deployed files or same-named local folders was not checked

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `web/` | this demo | "the web app" a customer uses is `workers/api/public/store/` |
| `web/sw.js` | this folder's | four deployed service workers under `workers/api/public` |
