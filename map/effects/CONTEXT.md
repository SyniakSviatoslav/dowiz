# effects: what would a change hit

One job: route a stated change to the cards and files to open first. The waterfalls live in the cards; the full
file lists, each with its search pattern, live in [consumers.md](consumers.md) (generated).

## I am changing...

| Change | Open these cards | Then these files |
|---|---|---|
| the set of currencies, or a currency's decimals | [currency](../objects/money/currency.md), [browser-money](../objects/money/browser-money.md), [display-rates](../objects/fx/display-rates.md) | `crates/dowiz-core/src/money.rs`, `tools/gen-vocab/src/read.rs`, `workers/api/src/services/ordering/rates.rs`, `workers/api/public/room/logic.js` |
| how a dish or an option is priced | [basket-pricer](../objects/cart/basket-pricer.md), [product-price](../objects/prices/product-price.md), [store-cart](../objects/cart/store-cart.md) | `workers/api/src/services/ordering/pricing.rs`, `crates/dowiz-hub/src/modifiers.rs`, `workers/api/public/store/state.js` |
| how an order's total is built | [place-order](../processes/place-order.md), [kernel-order](../objects/cart/kernel-order.md), [delivery-fee](../objects/prices/delivery-fee.md) | `workers/api/src/storefront.rs`, `workers/api/src/command/place.rs`, `workers/api/src/services/ordering/tax_block.rs`, `workers/api/public/store/cart.js` |
| the delivery fee rule | [delivery-fee](../objects/prices/delivery-fee.md) | `workers/api/src/services/ordering/fulfilment.rs`, `workers/api/public/store/how.js` |
| a tax rate, rounding or the tax block | [tax-law](../objects/money/tax-law.md), [money-scale](../objects/money/money-scale.md) | `crates/dowiz-core/src/tax.rs`, `workers/api/src/services/ordering/tax_block.rs`, `workers/api/src/fiscal/ebills_body/adjust.rs` |
| paying in another currency, or the rate's unit | [payment-fx](../objects/fx/payment-fx.md), [take-payment](../processes/take-payment.md), [till-money](../objects/money/till-money.md) | `crates/dowiz-hub/src/room/pay/fx.rs`, `crates/dowiz-hub/src/room/pay.rs`, `workers/api/public/room/logic.js`, `workers/api/src/fiscal/document.rs` |
| how a price is shown, or shown in another currency | [browser-money](../objects/money/browser-money.md), [display-rates](../objects/fx/display-rates.md) | `workers/api/public/lib/money.js`, `workers/api/public/lib/vocab.js` (generated), the four `kit/screens` fallbacks |
| the cart in the browser | [store-cart](../objects/cart/store-cart.md) or [kit-basket](../objects/cart/kit-basket.md) | `workers/api/public/store/state.js`, `workers/api/public/kit/basket.js` |
| a wallet balance, top-up or wallet payment | [wallet-journal](../objects/money/wallet-journal.md), [money](../objects/money/money.md) | `crates/dowiz-core/src/ledger_account.rs`, `workers/api/src/wallet.rs`, `workers/api/src/command/pay/wallet.rs` |
| `money.rs` itself | every card of [money/](../objects/money/_index.md) whose `entity` is that file | `kernel/src/money.rs` (re-exports all of it), `kernel/src/lib.rs:884` |
| the Rust `Cart`, `Journey`, `PriceCatalog`, `parse_price_minor`, `convert_all_to_eur_cents`, the order ledger or the total estimate | the card of that name; each is ghost or leftover | nothing on the deployed path; check `engine/`, `mesh-adapter/`, `web/` as the card lists |

## Copies kept in step by hand

A change to the left side must be repeated on the right; nothing generates or tests the pair together, as far as
this audit found.

| Rule | Server | Copy |
|---|---|---|
| unit price of a line | `workers/api/src/services/ordering/pricing.rs:148` | `workers/api/public/store/state.js:101-106` |
| delivery fee | `workers/api/src/services/ordering/fulfilment.rs:83-89` | `workers/api/public/store/how.js:53-58` |
| total = subtotal - cut + fee + tip | `workers/api/src/command/place.rs:183` | `workers/api/public/store/cart.js:132` |
| payment conversion and rounding | `crates/dowiz-hub/src/room/pay/fx.rs:52-63` | `workers/api/public/room/logic.js:104-107` |
| the currency set | `crates/dowiz-core/src/money.rs:46` | `workers/api/src/services/ordering/rates.rs:88`, `workers/api/public/room/logic.js:51` |
| the 1 000 000 scale | `crates/dowiz-core/src/money.rs:19` | see [money-scale](../objects/money/money-scale.md) |

## What points in from outside the tree

Not known. Nothing inside a repository names its outside consumers, and the owner was not asked in this audit.
Candidates to ask about: stored order envelopes and payment records (they hold `rate_ppm`, `total`, `vat_ppm` in
today's units), catalogue records on venues' objects, carts in customers' browsers, the Stripe account's currency
settings, the upstream at `open.er-api.com`, and any script or agent that calls `/api/public/rates`.

## Check

`python3 -I map/_tools/consumers.py` was rerun after the last pattern change, and `python3 -I map/_tools/links.py`
exits 0.
