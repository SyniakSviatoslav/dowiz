---
type: object
cluster: prices
universe: ghost
status: verified
verified: 2026-12-20 @ 7236a697
entity: crates/dowiz-core/src/ports/owner_surface.rs
description: ghost - parse_price_minor and the kernel menu-edit path; no caller outside its file
---

# Owner price parse

`ports::owner_surface`: `parse_price_minor`, `apply_menu_edit`, `place_order_with_menu_price`. A kernel-side path
from a typed price string to a catalog leaf.

## Why this shape

A price field is text until save, so no float reaches money
(`crates/dowiz-core/src/ports/owner_surface.rs:502-505`).

## Shape

- `parse_price_minor`: `crates/dowiz-core/src/ports/owner_surface.rs:506-549`
- it always multiplies the whole part by 100 (`:544-545`), whatever the currency; for lek, which has no minor
  unit, that is a factor of 100 if this is ever wired
- read, not run: the fractional part is added with a plus sign after the signed whole part (`:533-546`), so a
  negative input such as `-1.50` would come out as -50
- `apply_menu_edit`: `:558`; `place_order_with_menu_price`: `:589`

## Connected to

- **joins:** [price-catalog](price-catalog.md), [money](../money/money.md)
- **looks-like-but-is-not:** the live price write, [product-price](product-price.md), which receives an integer
  from the owner console and parses no text in Rust

## If you change this

- **Hits:** this file's tests. Grep for the three names finds no other file. The module itself is named by
  `crates/dowiz-core/src/hub_provisioning.rs`, `kernel/src/ports/mod.rs` and `kernel/tests/cap_verify_wire.rs`
  (for which symbols was not read).
- **Does not hit:** any price a venue has saved.

## Surfaces

| Surface | Role |
|---|---|
| any app or route | none |

## See

- Source: [owner_surface.rs](../../../../../crates/dowiz-core/src/ports/owner_surface.rs)
