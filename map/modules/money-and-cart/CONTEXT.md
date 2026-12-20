# How to walk this map

Open [effects/CONTEXT.md](effects/CONTEXT.md) when changing something, a cluster `_index.md` when asking what
something is. Read one card, then the source it cites. Do not load a whole cluster.

## Universes, as decided here

The deployed unit is the Worker crate `workers/api` (`workers/api/wrangler.toml:3`), which links `dowiz-kernel`,
`dowiz-hub` and `dowiz-core` (`workers/api/Cargo.toml:29`, `:32`, `:36`) and serves `workers/api/public/` as its
assets (`workers/api/wrangler.toml:111-112`).

| Universe | Evidence required |
|---|---|
| **live** | a non-test caller inside `workers/api/src`, `crates/dowiz-hub/src`, or an asset under `workers/api/public/`, or kernel code those call |
| **leftover** | a non-test caller exists, but only in crates the Worker does not link: `engine/`, `apps/courier/`, `mesh-adapter/`, `payment-adapters/`, `web/`, benches, examples, `bebop-lang/` oracles |
| **ghost** | no caller outside its own file and tests; a facade re-export in `kernel/src/lib.rs` is not a caller |

Not established by this audit: whether `web/` (root `wrangler.toml:5`, `pages_build_output_dir = "web"`), `engine/`
or `mesh-adapter/` are deployed anywhere. They are marked leftover because the Worker does not link them, not
because they are known to be off.

## Colliding names

| Name | Meaning 1 | Meaning 2 (and more) |
|---|---|---|
| `Money` | `dowiz_core::money::Money`, amount plus currency (`crates/dowiz-core/src/money.rs:79`) | `command::till::Money`, a map currency to amount (`workers/api/src/command/till.rs:46`); `engine::money_guard::Money` (`engine/src/checkout.rs:31`); in JS, `Money` is the module `lib/money.js` |
| `rate_ppm` / `ppm` | tax rate, capped at 1 000 000 (`crates/dowiz-core/src/tax.rs:47-52`) | payment rate, order MINOR units per payment MINOR unit (`crates/dowiz-hub/src/room/pay/fx.rs:9-12`); display rate, target per base in MAJOR units (`workers/api/src/services/ordering/rates.rs:94`); EUR per lek, times 100 inside (`crates/dowiz-core/src/money.rs:328-337`) |
| cart | browser cart of the storefront (`workers/api/public/store/state.js:83`) | browser basket of the kit UI (`workers/api/public/kit/basket.js:31`); kernel `Cart` (`crates/dowiz-core/src/cart.rs:35`); `CheckoutCart` (`engine/src/checkout.rs:49`); `CartSnapshot` (`crates/dowiz-core/src/wallet/draft.rs:37`) |
| `CartLine` | `crates/dowiz-core/src/cart.rs:16` | `crates/dowiz-core/src/wallet/draft.rs:44`, another struct |
| `Basket` | priced basket (`workers/api/src/services/ordering/pricing.rs:50`) | catalogue nodes for a basket (`workers/api/src/services/ordering/basket.rs:44`) |
| `Settled` | resolved payment currency (`crates/dowiz-hub/src/room/pay/fx.rs:42`) | `EscrowState::Settled` (`crates/dowiz-core/src/trading_escrow.rs:34`) |
| `LedgerEntry` | order ledger leg (`crates/dowiz-core/src/money.rs:170`) | a CI timing record (`tools/ci-truth/src/main.rs:468`) |
| catalog | venue catalogue image, `dowiz_hub::catalog` (`workers/api/src/services/ordering/basket.rs:13`) | kernel `PriceCatalog` (`crates/dowiz-core/src/catalog.rs:32`) |
| `storefront` | Worker module with the order route (`workers/api/src/storefront.rs:567`) | kernel journey state machine (`crates/dowiz-core/src/storefront.rs:1`) |
| `settle(` | `fx::settle` (`crates/dowiz-hub/src/room/pay/fx.rs:70`) | stock, escrow and SNN functions of the same name; grep `fx::settle` |
| `formatMoney` / `format_money` | JS wrapper over `lib/money.js` (`workers/api/public/kit/data.js:66`) | Rust `cart::format_money` (`crates/dowiz-core/src/cart.rs:145`), no caller |
| `MONEY_SCALE_MICRO` | `crates/dowiz-core/src/money.rs:19` | a second constant of the same name and value (`crates/dowiz-core/src/constants.rs:119`) |

## Where a comment and the code disagree

- `crates/dowiz-core/src/cart.rs:1-8` says both JS wrappers "become thin over" the kernel cart. No JS imports it:
  see [kernel-cart](objects/cart/kernel-cart.md).
- `workers/api/src/services/ordering/rates.rs:33` describes conversion as `amount * ppm / 10_000`; the code that
  converts divides by 1 000 000 after scaling decimals (`workers/api/public/lib/money.js:40-44`).
- `crates/dowiz-core/src/constants.rs:17` cites line 22 of `money.rs` for the scale; it is at
  `crates/dowiz-core/src/money.rs:19`.
- `workers/api/src/services/ordering/rates.rs:1` names the route `/api/rates`; it is registered as
  `/api/public/rates` (`workers/api/src/lib.rs:367`).
