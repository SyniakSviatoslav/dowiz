# effects: what a change in one module hits in the others

One job: route a change that crosses a module edge to the module maps to open. Changes inside one module are in that
module's own `effects/CONTEXT.md`. The file lists are generated: [modules.md](modules.md).

## I am changing...

| Change | Hits in other modules | Open |
|---|---|---|
| a public type or function of `dowiz-core` | `kernel` re-exports it by name; `worker-api` and `dowiz-hub` call it; the browser sees it only through the generated vocabulary | [dowiz-core](../modules/dowiz-core/AGENTS.md), then [modules.md](modules.md) section `dowiz-core` |
| a constant or enum the vocabulary carries (currencies, order kinds, statuses, the money scale) | `workers/api/public/lib/vocab.js` must be regenerated (`tools/gates/vocab.sh` fails otherwise); every app that reads it | [ui-lib](../modules/ui-lib/AGENTS.md), [money-and-cart](../modules/money-and-cart/AGENTS.md) |
| a record or image format in `dowiz-hub` or `einfile` | stored venue data; the three committed wasm readers in `ui-room` and `ui-store`; the migration law gate (`tools/gates/migration-law.sh`) | [dowiz-hub](../modules/dowiz-hub/AGENTS.md), [einfile](../modules/einfile/AGENTS.md), [ui-room](../modules/ui-room/AGENTS.md) |
| a route's path, body or answer in `worker-api` | the app that calls it; `tools/gates/body-fields.mjs`; `e2e` flows; `watch` probes if it is a probed route | [routes](../modules/worker-api/effects/routes.md), then the app's map |
| a module under `workers/api/public/lib/` | every app that imports it and every `sw.js` shell that lists it (`tools/gates/sw-shell.sh`) | [ui-lib](../modules/ui-lib/AGENTS.md) |
| a word in one app's dictionary | every other dictionary: one language set (`tools/gates/langs.mjs`) | the app's map |
| a control's name or place in an app | lessons that point at it (`tools/gates/learn.sh`); `e2e` selectors | [ui-platform](../modules/ui-platform/AGENTS.md), [e2e](../modules/e2e/AGENTS.md) |
| a gate, the deploy script or a workflow | every later deploy; nothing in the product | [gates-deploy](../modules/gates-deploy/AGENTS.md) |
| `tools/evals/collect/*` | the same code runs inside `dowiz-watch` at night (`workers/watch/src/evals.js:18-21`) | [watch](../modules/watch/AGENTS.md) |
| anything in a leftover or ghost module | nothing deployed; see its `CONTEXT.md` for who still compiles it | [inventory](../inventory.md) |
| the parts of leftover modules that live tooling reads: `bebop-lang/tools/slot.sh`, `bebop-lang/formal/`, `tools/learn/`, `tools/deps/`, `tools/integrations/`, `tools/eqc-rs/`, `docs/learn/lessons/`, `docs/operations.md`, `rust-toolchain.toml`, `deny.toml` | a gate, the deploy script, a live crate's tests, or the lessons every app shows | [bebop-lang](../modules/bebop-lang/CONTEXT.md), [tools-misc](../modules/tools-misc/CONTEXT.md), [docs](../modules/docs/CONTEXT.md), [documents](../modules/documents/CONTEXT.md) |

## Copies kept in step by hand

The one home of this table. A rule that lives on both sides of a module edge with no generator and no gate between
them, as far as this audit found; a change to the left must be repeated on the right. Cards link here.

| Rule | Server (`worker-api`, `dowiz-hub`, `dowiz-core`) | Copy (`ui-store`, `ui-room`, `ui-lib`) |
|---|---|---|
| unit price of a line | `workers/api/src/services/ordering/pricing.rs:148` | `workers/api/public/store/state.js:101-106` |
| delivery fee | `workers/api/src/services/ordering/fulfilment.rs:83-89` | `workers/api/public/store/how.js:53-58` |
| total = subtotal - cut + fee + tip | `workers/api/src/command/place.rs:183` | `workers/api/public/store/cart.js:132` |
| payment conversion and rounding | `crates/dowiz-hub/src/room/pay/fx.rs:52-63` | `workers/api/public/room/logic.js:104-107` |
| the currency set | `crates/dowiz-core/src/money.rs:46` | `workers/api/src/services/ordering/rates.rs:88`, `workers/api/public/room/logic.js:51` |
| the 1 000 000 scale | `crates/dowiz-core/src/money.rs:19` | see [money-scale](../modules/money-and-cart/objects/money/money-scale.md) |

Pairs that ARE guarded, and so are not in the table: the order event kinds (`tools/gates/event-kinds.sh`), the
generated vocabulary (`tools/gates/vocab.sh`), request bodies (`tools/gates/body-fields.mjs`), service worker shells
(`tools/gates/sw-shell.sh`), dictionaries (`tools/gates/langs.mjs`).

## What points in from outside the tree

Not known. Nothing inside a repository names its outside consumers, and the owner was not asked. Seen in the tree
and worth asking about: venues' stored logs and images in the Durable Objects and the KV namespace
(`workers/api/wrangler.toml`), the two R2 buckets, the Stripe account, Meta's Graph API templates
(`workers/api/src/channels.rs`), the eBills service (`workers/api/src/ebills/`), the printers that call
`/api/print/*`, the upstream at `open.er-api.com`, the GitHub workflows' secrets (`docs/operations.md`), carts and
offline queues in customers' and staff's browsers, and the sibling checkouts that `mesh-adapter`,
`agent-governance-wasm` and `llm-adapters` reach by path.

## Check

`python3 -I map/_tools/consumers.py` was rerun after the last table change in that file, and
`python3 -I map/_tools/links.py` exits 0.
