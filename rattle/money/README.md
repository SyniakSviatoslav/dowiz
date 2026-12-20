# money: dowiz money, fx and cart in Rattle

A reference model of three Rust modules, written in Rattle with `requires`/`ensures` contracts and
AnTT specs. Production stays Rust (and wasm); Rattle targets x86-64 Linux only. Nothing here is
built by Cargo or CI.

## What was checked

| Files | Tool | Result |
|---|---|---|
| `src/*.rt`, `proofs/*.antt` | Rattle (`bazel build`) | **not checked**: the Rattle compiler cannot be built on the box this was written on. Written, unchecked. |
| `specs/Lib.antt`, `specs/Laws.antt` | `antt check` (project `antt-project.json`) | **not checked**: the one attempt to build the checker failed (below). Written, unchecked. |

The AnTT checker's build stopped at its first crate: `error[E0658]: if let guards are experimental`
(`antt/crates/antt-matches/src/rec/serve.rs:164`). AnTT pins `nightly-2026-08-15`; the box had only
stable rustc 1.93.1. On a machine with that nightly, the check is `antt check specs` from this
folder (exit 0 means no hole and no error), and the Laws are written to be closed by `refl`,
`omega` or `grind`, so they are the first thing to run.

"Proved" is said of nothing in this folder unless a checker accepted it. The contracts are written
to be what the Rust code does, refusals included; whether Rattle can discharge them, and which goals
its default tactic leaves, is open until a build runs.

Syntax that no checker has read here, and may need changing at the first build: an `elim` over a
generated enum inside a clause (`λ e. elim e.kind [ types.EntryKind.Earn ↦ true | … ]`), and the
`.0` field of the tuple struct `RatePpm` in a clause.

`antt-project.json` mounts `std`, `native` and `RattleIntegers` by absolute paths into a Rattle
checkout at `/root/rattle-src/rattle`; on another machine, change those three paths.

## Layout

- `src/lib.rt`: money.rs. `src/tax.rt`: the tax law money.rs calls (tax.rs, eqc_gen.rs).
- `specs/Lib.antt`: every definition a contract uses. Plain AnTT over `std`, `native` and
  `RattleIntegers`, so that AnTT alone checks it; crate types enter as parameters.
- `specs/Laws.antt`: facts about the specs that need no Rattle, including the worked values of the
  Rust tests and the counterexamples behind the findings.
- `proofs/`: loop invariants and the default tactic (Rattle only).

One departure everywhere: a refusal is a `MoneyError` variant, one per Rust message, where Rust
returns a `String`.

## money.rs: function by function

| Rattle | Rust | Contract |
|---|---|---|
| `Currency::code` | money.rs:48 | the three codes, byte for byte |
| `Currency::from_code` | money.rs:55 | exactly the three codes; anything else `None` |
| `Currency::minor_units` | money.rs:67 | ALL 0, EUR 2, USD 2 |
| `Money::new` | money.rs:85 | fields as given |
| `Money::checked_add` | money.rs:91 | other currency refused; else the exact sum iff it fits `i64`, refusal iff not |
| `Money::checked_neg` | money.rs:112 | exact negation iff it fits (`i64::MIN` refused) |
| `Money::checked_sub` | money.rs:125 | as `checked_add` |
| `reversed_leg` | money.rs:184 | a reversal naming the earn, amount the negation, the pair sums to 0; `NegOverflow` exactly when the negation does not fit |
| `ledger_append` | money.rs:205 | duplicate id refused; an earn appended; a reversal with no link refused; every accepted result is `ledger ++ [entry]` with the conditions the Rust code checks |
| `ledger_sum` | money.rs:250 | the sum of the live earn amounts, under a `requires` that every partial sum fits (finding 3) |
| `reverse_transfer` | money.rs:272 | unknown earn refused; an accepted result appends one reversal of that earn |
| `compute_line_total` | money.rs:296 | `(product + Σ modifiers) × quantity` iff every partial unit and the product fit; each refusal names which step failed |
| `assert_non_negative` | money.rs:312 | refusal iff `total < 0` |
| `convert_all_to_eur_cents` | money.rs:328 | rate ≤ 0 refused; else `specs.eur_cents_exact` (the Rust rounding exactly) iff it and its `i128` steps fit |
| `compute_delivery_fee` | money.rs:381 | `specs.delivery_fee`, the ladder in the Rust order |
| `estimate_order_total` | money.rs:401 | fee as the ladder; `fee_known` iff a fee; tax as `tax_of`; total the checked sum iff fee and tax are known; `min_not_met` iff `subtotal < min` |
| `tax::tax_of` | tax.rs:92 | the organ's value iff it fits `i64` |
| `tax::apply_tax_exclusive_int` | eqc_gen.rs:30 | `specs.tax_exclusive` iff it fits |
| `tax::apply_tax_inclusive_int` | eqc_gen.rs:50 | `specs.tax_inclusive` iff it fits; takes `u32` as `tax_of` passes it |

Ported 16 of 16 functions of money.rs's non-test code, plus `tax_of` and the two organs it calls,
plus three private scans (`holds_id`, `is_reversed`, `find_earn`) that stand for the iterator
closures (`any`, `find`) of `ledger_append` and `ledger_sum`.
`MONEY_SCALE_MICRO` is `specs.ppm`. The re-exports of `crate::tax` (`summarise`, `TaxLine`,
`TaxSummary`, …) are not ported: they are tax.rs, not money.rs, and money.rs's functions do not use
them. The Rust tests are not ported as tests; their values are lemmas in `specs/Laws.antt`.

Where the Rust code uses `checked_*` on a step that cannot fail (the `i128` product of an `i64` and a
`u32`), the port writes a plain operator: Rattle then has to prove that it cannot overflow.

## fx.rs: function by function

| Rattle | Rust | Contract |
|---|---|---|
| `fx::convert` | fx.rs:52 | rate < 1 refused; else `specs.fx_exact` iff it fits `i64`; each refusal names its step |
| `fx::settle` | fx.rs:70 | an accepted payment with no rate pays `amount` as it is and was sent no rate; one with a rate pays the conversion, at least 1 |

Ported 2 of 2 functions and the constant `RATE_SCALE`. Refusals are `FxError` variants, one per
Rust message, where the Rust code returns `Refused::Invalid(String)`. Not covered by `settle`'s
contract: which currency an accepted payment names, and which refusal an unknown code gives (the
code does it; the contract does not say it).

`convert`'s "amount × rate overflows" refusal can never happen: an `i64` times an `i64` plus 500 000
fits an `i128`. The contract keeps the refusal's condition, which is then false, so proving it shows
that the branch is dead. The fx.rs header's "amount and rate are both ≥ 1 here" holds for the
amount only through the caller (pay.rs:181 refuses `amount < 1` before `settle`); `convert` itself
gives `convert(-2000, 975_000) = -1949` where the exact value is -1950 (finding 1's rounding,
inferred from the formula).

## cart.rs: function by function

| Rattle | Rust | Contract |
|---|---|---|
| `Cart::new` | cart.rs:40 | no lines |
| `Cart::add` | cart.rs:46 | negative refused, nothing changed; 0 removes the key; a key present gets `saturated(qty + old)` at its index, other lines unchanged; a new key is appended |
| `Cart::remove` | cart.rs:70 | every line with the key dropped, the rest in order |
| `Cart::clear` | cart.rs:75 | no lines |
| `Cart::len`, `is_empty`, `lines` | cart.rs:79, 83, 95 | the length, whether it is 0, the lines |
| `Cart::item_count` | cart.rs:88 | Σ qty, under a `requires` that every partial sum fits (finding 7) |
| `Cart::price` | cart.rs:101 | an accepted result has one priced line per cart line in order, each total `qty × unit`, subtotal = Σ line totals, every partial sum fitting |
| `Cart::reconcile` | cart.rs:128 | the lines left are a sublist of the old, in order |
| `format_money` | cart.rs:145 | `specs.money_text`, under `requires decimals < 20` (finding 8) |

Ported 11 of 11 functions. `price` and `reconcile` take the closure with an `Unconditional` bound
and say nothing of its answers, which have no contract in the Rust code either; `price`'s "every
refusal is an overflow" is in the code, not the contract. `format_money` writes digits with two
helpers (`push_decimal`, `push_fixed`) where the Rust code uses `format!`. The minor/major split is
exact (`Laws.major-fraction-roundtrip`, `Laws.fraction-below`), and the Rust tests' strings are
`Laws.text-*`.

## Findings on the Rust code

1. **money.rs:337, rounding below zero.** `(prod + b/2) / b` in `i128` rounds toward zero after the
   shift, so it is half-up only for `prod ≥ 0`. `convert_all_to_eur_cents(-100_000, 7_500)` returns
   `Ok(-74_999)`; the exact value is `-75_000` (measured on a verbatim copy; the Rust test
   `green_all_to_eur` pins `-74_999`). `Laws.rust_rounding-negative-example` and
   `Laws.half_up-negative-example` state both values. The same shift is in `eqc_gen.rs:40`, so
   `tax_of` on a negative base (a refund) rounds the same way: `tax_of(-14, 100_000, false)` gives 0
   where half-up gives -1 (inferred from the formula, not run).
2. **money.rs:337, unchecked `+ b / 2`.** The product is checked, the shift is not.
   `convert_all_to_eur_cents(371737687963301161, 4576915092807753696)`: both arguments fit `i64`, the
   product times 100 fits `i128`, the shift does not. Measured on a verbatim copy: with overflow
   checks on, a panic ("attempt to add with overflow", exit 101); with `-O`, the wrapped value fails
   the `i64` narrowing and gives `Err("EUR conversion overflow")`. The port checks the shift and
   refuses, which is the release behaviour. `Laws.overflow-product-fits` and
   `Laws.overflow-shift-does-not-fit` state it.
3. **money.rs:250-265, unchecked sum.** `ledger_sum` returns `i64` and sums with `.sum()`: two earn
   legs of `i64::MAX` and `1` overflow (a panic under overflow checks, a wrap otherwise). The port
   keeps the signature and states the condition as a `requires` (inferred from the code, not run).
4. **money.rs:213-217 with 256-262, an earn that names an earn.** `ledger_append` accepts an `Earn`
   whatever its `reverses` holds, and `ledger_sum` leaves out every earn that ANY entry names. So
   `[Earn{id 1, 500}, Earn{id 2, 300, reverses: Some(1)}]` is accepted, sums to 300 although earn 1
   was never compensated, and a real reversal of earn 1 is then refused as "already reversed".
   `Laws.earn-naming-an-earn-hides-it` computes the 300.
5. **money.rs:250, currencies mixed.** `ledger_sum` adds `amount.minor` of every currency:
   `[Earn{1, 1000 ALL}, Earn{2, 1000 EUR}]` sums to 2000, the cross-currency sum money.rs:29-32 says
   must never happen (inferred from the code).
6. **cart.rs:59, a silent clamp.** Adding to an existing line uses `saturating_add`: after
   `add("p", "", i64::MAX)`, `add("p", "", 1)` returns `Ok(())` and the quantity stays `i64::MAX`;
   the 1 is lost with no refusal (inferred from the code). The port keeps the clamp in its contract.
7. **cart.rs:89, unchecked sum.** `item_count` sums with `.sum()`: lines `("a", i64::MAX)` and
   `("b", 1)` overflow (inferred from the code). The port states the condition as a `requires`.
8. **cart.rs:148, `10u64.pow(decimals)`.** It overflows for `decimals ≥ 20`, a panic under overflow
   checks (inferred from the code). Latent: `Currency::minor_units` gives 0 or 2. The port states
   `decimals < 20` as a `requires`.
