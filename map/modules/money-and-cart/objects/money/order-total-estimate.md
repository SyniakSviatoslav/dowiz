---
type: object
cluster: money
universe: leftover
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/money.rs
description: leftover - the kernel's display estimate of fee, tax and total; used by web/ only
---

# Order total estimate

`FeeConfig`, `OrderTotalConfig`, `OrderTotalEstimate`, `compute_delivery_fee`, `estimate_order_total`: a mirror
that predicts what a client may show, returning `None` where it cannot know.

## Why this shape

It never charges; a fee or tax it cannot compute degrades to `None` so no surface shows a number nobody backs
(`crates/dowiz-core/src/money.rs:340-346`, `:403-405`).

## Shape

- Types: `crates/dowiz-core/src/money.rs:349-378`
- `compute_delivery_fee`: pickup, then free threshold, then distance tiers (`None`), then flat: `:381-397`
- `estimate_order_total`: tax on the subtotal, checked sum: `:401-427`
- JSON bridge `estimate_order_total_logic`: `crates/dowiz-core/src/json_bridge.rs:254-267`
- wasm export `estimate_order_total_js`: `kernel/src/wasm.rs:79-80`

## Connected to

- **looks-like-but-is-not:** [delivery-fee](../prices/delivery-fee.md), the rule that is charged, whose order of
  checks differs (free threshold before the kind of order), and `totalsBlock` in the browser
  (`workers/api/public/store/cart.js:126-133`), which is what the storefront shows

## If you change this

- **Hits:** `web/src/app.mjs:145-146` and `:426`, `web/src/lib/kernel/kernel_client.mjs:112-116`, their tests;
  the wasm glue under `kernel/pkg*`; `bebop-lang/bench/oracles/rust/src/bin/money.rs`.
- **Does not hit:** the Worker and its assets. No file under `workers/api` names these symbols.

## Surfaces

| Surface | Role |
|---|---|
| `web/` demo shell | reads |
| Worker storefront | none |

## See

- Source: [money.rs](../../../../../crates/dowiz-core/src/money.rs)
