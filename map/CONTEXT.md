# How to walk the general map

One job: say how the modules join, so a reader knows which module map to open next. Open
[effects/CONTEXT.md](effects/CONTEXT.md) when changing something that crosses a module edge; open a module's own
`AGENTS.md` for anything inside it. Do not load two module maps unless a row here sends you to both.

## Universes

Decided per area in [inventory.md](inventory.md), from deploy evidence:

| Universe | Meaning here |
|---|---|
| **live** | uploaded as the Worker `dowiz-api` or `dowiz-watch`, linked into one, built into a committed asset of one, or a gate that CI or the deploy runs before an upload |
| **leftover** | still compiled, tested or imported by something, but on no path to an upload |
| **ghost** | no importer, builder or runner found by `git grep` |

Inside a live module a noun can still be leftover or ghost; the module's own map says so card by card.

## How the modules join

Each row is a kind of link, the evidence for it, and what guards it. "Guard" is a gate that fails when the two sides
drift; where the column says none, the pair is kept in step by hand.

| From | To | Link | Evidence | Guard |
|---|---|---|---|---|
| `worker-api` | `kernel`, `dowiz-hub`, `dowiz-core` | Cargo path dependency | `workers/api/Cargo.toml:29`, `:32`, `:36` | the compiler |
| `dowiz-hub` | `einfile`, `dowiz-core` | Cargo path dependency | `crates/dowiz-hub/Cargo.toml:14`, `:28`, `:46`, `:71` | the compiler |
| `kernel` | `dowiz-core` | re-export (`pub use dowiz_core::...`) | `kernel/Cargo.toml:149`, `kernel/src/lib.rs:22` | the compiler |
| every `ui-*` app | `ui-lib` | ES module import of `/lib/...` | [effects/modules.md](effects/modules.md), section `ui-lib` | `tools/gates/sw-shell.sh`: each service worker lists every module its page imports |
| every `ui-*` app | `worker-api` | HTTP: the 269 routes | [routes](modules/worker-api/effects/routes.md) | `tools/gates/body-fields.mjs` (browser senders against the Worker's body structs), `tools/gates/ui-reach.sh` (no route without a screen) |
| `ui-lib` | `dowiz-core` | generated file `workers/api/public/lib/vocab.js`, written by `tools/gen-vocab` | `tools/gen-vocab/src/read.rs:132` | `tools/gates/vocab.sh`, `tools/gates/vocabulary.sh` |
| `ui-*` | `dowiz-hub` | the set of order event kinds, spelled in Rust (`crates/dowiz-hub/src/event.rs:15`) and in the browser | `tools/gates/event-kinds.sh:21-22` | that gate |
| `ui-room`, `ui-store` | `dowiz-hub`, `einfile` | committed wasm (`tablet.wasm`, `board.wasm`, `verify.wasm`) built from crates | `crates/dowiz-hub-wasm/tablet.sh:72`, `crates/dowiz-canvas/build.sh:42`, `crates/dowiz-hub-wasm/verify.sh:52` | the `.wasm.src` digest, checked at deploy (`tools/deploy/deploy.sh:91-93`) for the tablet |
| every `ui-*` app | every other | one language set across all dictionaries | `tools/gates/langs.mjs` | that gate |
| `ui-platform` lessons | every app's controls | a lesson names a control that exists | `tools/gates/learn.sh` | that gate |
| `watch` | `gates-deploy` | imports `tools/evals/collect/*` as the same code | `workers/watch/src/evals.js:18-21` | `run-all.sh` row `evals-harness` (`tools/gates/run-all.sh:112`) |
| `watch` | `worker-api` | HTTP probes of the live hub | `workers/watch/src/probes.js` | none: a changed route answer shows as a down mail |
| `gates-deploy`, `e2e` | everything live | read source by path and drive the running hub | [effects/modules.md](effects/modules.md) | they are the guard |
| `worker-api` | `ui-store`, `ui-platform` | serves `/` from an asset chosen by Host | `workers/api/src/lib.rs:246` | none found |

## Noun cards: the selection rule

A module map gets an object card for a noun when the module's `CONTEXT.md` alone cannot answer "what would a change
hit": the noun is used by more than one module, or it is a wire shape, a stored format, or a copy kept in step with
another module. Everything else stays a table row in the module's `CONTEXT.md` with its `path:line`.

## Names that mislead across modules

| Name | Meaning 1 | Other meanings |
|---|---|---|
| hub | `crates/dowiz-hub`, a Rust crate | a venue ("a client's hub", `workers/api/src/platform.rs`); `HubImages`, the Durable Object holding one venue (`workers/api/src/hubdo.rs:130`) |
| kernel | `kernel/`, a facade crate | the domain it re-exports, which is `crates/dowiz-core` |
| courier | the browser app `workers/api/public/courier/` | the Worker module `workers/api/src/courier.rs`; `services/courier/` (roster and invites); the leftover crate `apps/courier` |
| room | the staff app `workers/api/public/room/` | `crates/dowiz-hub/src/room/` (tables, sittings, payments); `workers/api/src/services/orders/room/` (its routes) |
| platform | `workers/api/src/platform.rs`, creating venues | `workers/api/public/platform/`, the landing page and hub screen; `packages/platform`, ghost |
| catalog / catalogue | `dowiz_hub::catalog`, a venue's menu image | `services/catalogue/` (its routes); `crates/dowiz-core/src/catalog.rs` (`PriceCatalog`, no deployed caller) |
| storefront | `workers/api/src/storefront.rs`, menu and order routes | `workers/api/public/store/`, the app; `crates/dowiz-core/src/storefront.rs`, a journey machine with no deployed caller |
| `web` | the leftover folder `web/` | "the web app", which is `workers/api/public/` |
| `engine` | the leftover crate `engine/` | nothing deployed; engines named in docs are this crate |
| `deploy` | `tools/deploy/`, the scripts that upload | `deploy/`, systemd units for a database server the product no longer runs |

## Leftover and ghost modules

Each has `modules/<name>/AGENTS.md` and `CONTEXT.md` and no cards. The list and the evidence are in
[inventory.md](inventory.md): thirteen leftover (`engine`, `apps-courier`, `wasm`, `web`, `mesh-adapter`, `adapters`,
`agent-lane`, `bebop-lang`, `tools-misc`, `deploy-units`, `docs`, `agent-config`, `documents`) and three ghost
(`loose-ts`, `packages`, `spikes-and-output`).

## Check

`python3 -I map/_tools/consumers.py` was rerun after the last table change in that file, and
`python3 -I map/_tools/links.py` exits 0.
