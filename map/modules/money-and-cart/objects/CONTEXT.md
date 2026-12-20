# objects: the nouns of money and cart

One job: one card per noun, each with its universe and its first-order waterfall.

| Cluster | Asks | Index |
|---|---|---|
| `money/` | what is an amount, a currency, a tax, a ledger | [money/_index.md](money/_index.md) |
| `cart/` | what holds the lines a customer chose, and who prices them | [cart/_index.md](cart/_index.md) |
| `fx/` | what happens when two currencies meet | [fx/_index.md](fx/_index.md) |
| `prices/` | where a price is written, read and turned into a fee | [prices/_index.md](prices/_index.md) |

## Check

`python3 -I map/_tools/links.py` exits 0, and each cluster's `_index.md` was regenerated after the last card edit
with `python3 -I map/_tools/index.py modules/money-and-cart/objects/money` (and `cart`, `fx`, `prices` the same way).
