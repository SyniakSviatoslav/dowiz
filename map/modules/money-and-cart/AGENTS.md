# money-and-cart: module map

One module map of the [general map](../../AGENTS.md). It is a view across `dowiz-core`, `dowiz-hub`, `worker-api`
and the browser apps, and owns no folder: money types, carts, currency exchange and prices. It says what each
noun is, whether it is wired, and what else moves when it changes. The code is the source of truth; cards cite it.

Audited at commit `7236a697` on 2026-12-20. A card older than the file it cites is stale: re-read the file.

## Where things live

| Folder | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | how to walk the map, the three universes, every colliding name |
| [objects/](objects/CONTEXT.md) | one card per noun, in four clusters: `money/`, `cart/`, `fx/`, `prices/` |
| [processes/](processes/CONTEXT.md) | the two movements that run: placing an order, taking a payment |
| [effects/](effects/CONTEXT.md) | "I am changing X": the cards to open, and every consumer file with its grep |
| [_meta/schema.md](_meta/schema.md) | card types, frontmatter, status and universe values |
| `map/_tools/` | shared by every module map: `links.py`, `index.py`, `consumers.py` (table `NOUNS`) |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing a type, function or price rule | [effects/CONTEXT.md](effects/CONTEXT.md), its row | the cards that row names |
| asking "what is X" | the cluster's `_index.md` under `objects/` | one card |
| asking "is X used" | the card's `universe:` line and its Hits | the grep in [effects/consumers.md](effects/consumers.md) |
| following money through a request | [processes/](processes/CONTEXT.md) | one process card |
| adding or correcting a card | [_meta/schema.md](_meta/schema.md) | `python3 -I map/_tools/links.py` exits 0 |

## Names that mislead (full table in CONTEXT.md)

- **The cart a customer uses is JavaScript**, in `workers/api/public/store/`. The Rust `Cart` in
  `crates/dowiz-core/src/cart.rs` has no caller on the deployed path.
- **The price that is charged** comes from the Worker's `price_basket`, not from `PriceCatalog` in the kernel.
- **`Money`** is three different types; **`rate_ppm`** is four different units; **`Settled`**, **`CartLine`**,
  **`LedgerEntry`** and **`Catalog`** each name two unrelated things.

## The one rule

A card marked `verified` cites `path:line` read at the commit above. Universe (live, leftover, ghost) is decided by a
caller found by grep, never by a name or a comment.
