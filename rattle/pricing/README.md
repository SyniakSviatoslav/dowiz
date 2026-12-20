# pricing: dowiz's basket pricer in Rattle

A reference model of the function that decides what a customer is charged for a basket,
`price_basket` in `workers/api/src/services/ordering/pricing.rs`, and the option pricer it calls,
`price` in `crates/dowiz-hub/src/modifiers.rs`. Written in Rattle with `requires`/`ensures`
contracts and AnTT specs. Production stays Rust (and wasm); nothing here is built by Cargo or CI.

## What was checked

Nothing. Every file here is written and unchecked.

| Files | Tool | Result |
|---|---|---|
| `src/*.rt`, `proofs/*.antt` | Rattle (`bazel build`) | **not run**: the Rattle compiler cannot be built on the box this was written on |
| `specs/Lib.antt`, `specs/Laws.antt` | `antt check specs` | **not run**: the AnTT checker needs a nightly Rust the box does not have (see `../money/README.md`) |

The Laws are written to close by `refl`, `omega` or `grind`, so they are the first thing to run. The
generated record names in `proofs/Invariants.antt` (`price_basket-given`, `loop-w`, ...) follow the
naming rule of the Rattle skill and are not confirmed. `antt-project.json` mounts the money crate's
specs by a relative path whose form no checker has read.

## Layout

- `src/lib.rt`: pricing.rs (`price_basket`, one line of its loop as `price_line`, `own_rate`), plus
  `RatePpm::parse` on a `u64` (`rate_of_u64`), `Station::of_line` (`station_of`) and the lookup.
- `src/modifiers.rt`: modifiers.rs (`Group::required`, `price`, and the scans its iterator chains
  stand for).
- `specs/Lib.antt`: the definitions the contracts use, plain AnTT; crate types enter through
  projections. It imports `Rattle.money.specs` (`InI64`, `PrefixSumsFit`, `sum_ℤ`, `bytes_eq`,
  `saturated_i64`, ...) rather than copying them, hence the dependency on `//rattle/money`.
- `specs/Laws.antt`: facts needing no Rattle: the folds the invariants use, worked values of the
  Rust rules, and the overflow inputs behind the findings.
- `proofs/`: loop invariants and the default tactic.

## Decisions taken for the operator

| # | Decision | Trade |
|---|---|---|
| D1 | The catalogue is a slice of records already read from their JSON (`Product`), looked up by the first equal id; the Rust code takes a closure answering raw JSON text | serde, `groups_of`, `split_objects`, `str_field`, `int_field` are not ported, so nothing here says how a stored record becomes these fields (finding F4 lives in that gap). A Rattle JSON reader would be most of the work and none of the money. |
| D2 | Where the Rust code's `+`/`*` wraps (no door bounds the inputs), the port refuses: `UnitOverflow`, `LineOverflow`, `SubtotalOverflow`, status 400 | The port is not the Rust behaviour there. On checkout the end result matches (the kernel's checked recompute refuses with 400 too); on the promo preview the Rust code quotes a wrapped number and the port refuses. |
| D3 | The option delta keeps `saturating_add` | Contract states a saturating fold (`specs.sat_sum`), not a sum |
| D4 | Enum variants with named fields are tuple variants, same field order; message strings are enums (`Unread`, `ModError`) | `Refusal::text` and `ModError`'s `Display` are not ported |
| D5 | `vat_ppm` is `Option<Option<u64>>` (absent or null / a value `as_u64` refuses / a `u64`) | Which JSON values are "refused" is `serde_json`'s `as_u64`, not modelled |
| D6 | No rounding is ported, because there is none: every value on this path is an integer in minor units | - |

## pricing.rs and modifiers.rs, function by function

| Rattle | Rust | Contract |
|---|---|---|
| `price_basket` | pricing.rs:108-165 | accepted: one line per want, in order, each `LinePriced` (quantity 1..=99, record readable, `available == Some(true)`, price `≥ 0`, options accepted, `price + delta` fits, unit `max(0, price + delta)`, `unit × quantity` fits), product id, quantity, options and name as the Rust code sets them; **subtotal = Σ unit × quantity over the lines, every partial sum fitting `i64`**. The first want's bad quantity refuses `Quantity`; a `Quantity` refusal names a want with a bad quantity; an empty want list gives subtotal 0. |
| `price_line` | pricing.rs:115-162 (the loop body) | the same per line, plus: bad quantity refuses first; an id not in the catalogue refuses `Unknown` (after the quantity check); `UnitOverflow` and `LineOverflow` hold only for inputs whose exact value does not fit |
| `own_rate` | pricing.rs:170-180 | absent or null gives no rate; a `u64 ≤ 1 000 000` gives it; anything else refused (`specs.own_rate_value`) |
| `rate_of_u64` | tax.rs:60-86 on `n.to_string()` | `Ok(n)` iff `n ≤ 1 000 000`; `VatTooLarge` from `2³²`, `VatAboveMax` between |
| `station_of` | bell_route.rs:63-69 | `bar`, `sushi`, otherwise the kitchen |
| `find` | the closure `nodes.product` (storefront.rs:568) | the first index with that id |
| `Refusal::status` | pricing.rs:85-91 | 400 for `Quantity`/`Unknown`, 409 for `NoPrice`, 500 for `Unreadable` (the code also maps `Options` 400, `Unavailable` 409, the port's overflows 400) |
| `modifiers::price` | modifiers.rs:245-288 | `Ok` exactly when `specs.selection_ok` (every chosen id on the dish; each group: none picked only if not required, at most `max` when `max > 0`, at least `min`, every picked option available); delta = saturating fold of the picked deltas, group by group; `Unknown(id)` names a chosen id on no group |
| `Group::required` | modifiers.rs:39-41 | `min ≥ 1` |
| `is_chosen`, `has_option`, `on_dish_of`, `count_picked`, `add_picked` | modifiers.rs:248, 257-262, 279-285 | the scans the Rust iterator chains do, each equal to its spec |

Ported 6 of the 13 dowiz functions on `price_basket`'s live path: `price_basket`, `own_rate`,
`RatePpm::parse` (on the `u64` texts it is given here only), `modifiers::price`, `Group::required`,
`Refusal::status`; plus `Station::of_line` in full and the lookup. Not ported: `groups_of`,
`split_objects`, `str_field`, `int_field` (D1), `Refusal::text`, `ModError`'s `Display` (D4).
Not covered by `price_basket`'s contract: which refusal comes when several apply beyond the first
quantity, the station a line carries (`station_of` has its own contract), and `Priced.chosen`.

## Findings on the Rust code

The doors are listed in the lane notes with `path:line`; in short: quantity is 1..=99, the number
of lines and every price, delta and fee have no upper bound, and the Worker's release profile has no
`overflow-checks` (`workers/api/Cargo.toml:70-73`), so an overflow wraps.

1. **F1, pricing.rs:149, unchecked line total and sum.** `subtotal += unit_price * w.quantity`
   wraps. A record priced `9223372036854775807` and one line of quantity 2 gives `-2`
   (`Laws.line-overflow-input`). The largest unit that never wraps at quantity 99 is
   `93165374109644200` (`Laws.largest-unit-at-99`). Checkout is protected end to end: the kernel
   recomputes the sum with checked arithmetic (`crates/dowiz-core/src/domain.rs:147-156`) and
   refuses, but `storefront.rs:620` first compares the wrapped subtotal with the venue minimum and
   can answer 409 "below minimum order" instead. The promo preview (`preview.rs:61-79`) has no
   recompute and quotes the wrapped subtotal. Only staff with the catalogue capability can set such
   a price; a customer alone needs a price of about 3.07 × 10¹⁰ and some 3 million lines in one
   100 MB body (computed; the body limit is the platform's, not measured).
2. **F2, pricing.rs:148, unchecked `price + delta`.** A price of `i64::MAX` with a `+1` option wraps
   to `i64::MIN`, and `.max(0)` makes the line FREE (`Laws.unit-overflow-input`). The kernel cannot
   see it: a unit price of 0 is valid.
3. **F3, modifiers.rs:283, a silent clamp.** `saturating_add` keeps a delta of `i64::MAX` at
   `i64::MAX` when another `+1` comes (`Laws.sat_sum-clamps`): the sum is not the sum, with no
   refusal. It then feeds F2.
4. **F4, modifiers.rs:141, an unreadable delta is zero.** `int_field(..,"priceDelta").unwrap_or(0)`:
   `12.5`, `1e3`, a quoted `"200"` and a number past `i64` all price the option at 0, while the
   browser's `lineUnit` (`workers/api/public/store/state.js:104`) reads `"200" | 0` as 200 and
   `12.5 | 0` as 12. `int_field`'s own comment says `None` is the honest answer; the caller turns it
   into a price. No Worker route writes `modifierGroups` (grep), so only records already stored can
   hold one. Outside this port (D1).
5. **F5, modifiers.rs:273-275 against :39-41.** The comment calls "pick two sauces or none" a real
   rule, but `required` is `min >= 1`, so a group with `min: 2` refuses none picked too
   (`Laws.two-or-none-none`). The rule cannot be expressed.
6. **F6, storefront.rs:841 and command/place.rs:183, unchecked totals.** `subtotal + fee + tip` (and
   `subtotal - cut + fee + tip`) are plain `+` after the kernel check; with a subtotal above
   `4611686018427387903` (one line of quantity 99 at a unit of `46582687054822101`, computed) a tip
   up to the subtotal wraps the stored total. A venue with inclusive tax refuses it in
   `tax_block.rs:51-58`; one with exclusive tax or none stores it. Outside this port (the totals are
   not in `price_basket`).
