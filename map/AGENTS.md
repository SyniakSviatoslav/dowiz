# dowiz map: the general map

A System map of this repository: one map per module under `modules/`, and this general map over them. It says what
each module is, whether it reaches production, and what a change in one module hits in the others. The code is the
source of truth; every map cites it. Read at commit `27694a89` on 2026-12-20.

## Where things live

| File | What it holds |
|---|---|
| [inventory.md](inventory.md) | every top-level area: what it is, deploy evidence, last commit, universe, module |
| [CONTEXT.md](CONTEXT.md) | the universes, how modules link (who links, imports or calls whom), names that mislead |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing module X": what it hits in other modules; the copies kept in step |
| [effects/modules.md](effects/modules.md) | generated: each module's size and the files of other modules that name it |
| `modules/<name>/AGENTS.md` | one module's own map: its nouns, movements and effects |
| `_tools/` | `consumers.py` (every generated list), `index.py` (card indexes), `links.py` (links resolve), `relink.py` |

## Modules

A module whose folder does not exist under `modules/` has no map yet. Live modules have noun cards; leftover and
ghost modules have an `AGENTS.md` and a `CONTEXT.md` only.

| Module | Universe | What it is | Map |
|---|---|---|---|
| `dowiz-hub` | live | a venue's logs and images: catalogue, room, stock, consent | [map](modules/dowiz-hub/AGENTS.md) |
| `worker-api` | live | the Worker `dowiz-api`: 269 routes, the venue's Durable Object | [map](modules/worker-api/AGENTS.md) |
| `ui-lib` | live | the browser library every app imports; the generated vocabulary | [map](modules/ui-lib/AGENTS.md) |
| `dowiz-core` | live | the domain: order machine, money, tax, ports | [map](modules/dowiz-core/AGENTS.md) |
| `kernel` | live | the facade crate over `dowiz-core`, plus maths | [map](modules/kernel/AGENTS.md) |
| `einfile` | live | the storage library under the hub | [map](modules/einfile/AGENTS.md) |
| `money-and-cart` | live | a view across modules: money types, carts, exchange, prices | [map](modules/money-and-cart/AGENTS.md) |
| `ui-admin` | live | the owner's console | [map](modules/ui-admin/AGENTS.md) |
| `ui-store` | live | the storefront a customer orders from | [map](modules/ui-store/AGENTS.md) |
| `ui-room` | live | the staff's room (point of sale), with the crates that build its wasm | [map](modules/ui-room/AGENTS.md) |
| `ui-courier` | live | the courier's app | [map](modules/ui-courier/AGENTS.md) |
| `ui-platform` | live | the landing page, the platform hub, the wiki and lessons | [map](modules/ui-platform/AGENTS.md) |
| `ui-kit` | live | a second customer app, served and linked from no other app | [map](modules/ui-kit/AGENTS.md) |
| `watch` | live | the Worker `dowiz-watch`: probes, nightly evals, mail | [map](modules/watch/AGENTS.md) |
| `gates-deploy` | live | gates, CI, deploy and rollback, evals, live probes | [map](modules/gates-deploy/AGENTS.md) |
| `e2e` | live | browser and API flows against a running hub | [map](modules/e2e/AGENTS.md) |
| `engine`, `apps-courier`, `wasm`, `web`, `mesh-adapter`, `adapters`, `agent-lane`, `bebop-lang`, `tools-misc`, `deploy-units`, `docs`, `agent-config`, `documents` | leftover | see [inventory.md](inventory.md) | `modules/<name>/` where it exists |
| `loose-ts`, `packages`, `spikes-and-output` | ghost | see [inventory.md](inventory.md) | `modules/<name>/` where it exists |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing something inside one module | that module's `AGENTS.md` | its `effects/CONTEXT.md` row |
| changing a type, wire shape or asset another module uses | [effects/CONTEXT.md](effects/CONTEXT.md) | the module maps that row names |
| asking "is this area used at all" | [inventory.md](inventory.md) | its row and evidence |
| asking "who uses module X" | [effects/modules.md](effects/modules.md), its section | the file list |
| adding or correcting a map | the module's `_meta/schema.md` or [CONTEXT.md](CONTEXT.md) | `python3 -I map/_tools/links.py` exits 0 |

## Names that mislead (more in CONTEXT.md)

- **`kernel/` is a facade.** Most of what its paths suggest lives in `crates/dowiz-core/`.
- **The courier app that runs is JavaScript** (`workers/api/public/courier/`); `apps/courier` is a Rust crate
  nothing deployed links.
- **`web/` is not the site.** The site is `workers/api/public/`; `web/` is a leftover shell.
- **`dowiz-hub` is a crate, "the hub" is a venue**, and `HubImages` is the Durable Object that holds one venue.
