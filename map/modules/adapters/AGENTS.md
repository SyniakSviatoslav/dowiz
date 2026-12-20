# adapters: module map

One module map of the [general map](../../AGENTS.md). Three small crates outside the kernel: `payment-adapters/`
(Stripe), `intake-adapters/` (Telegram, Meta) and `node/` (a mesh node's transport). Universe: leftover. The
deployed product's Stripe, Telegram and Meta code is in the Worker, not here. Read at commit `27694a89` on
2026-12-20: 13 files; last changed 2026-10-31, 2026-09-06 and 2026-10-31.

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | why they are leftover, their nouns, where the deployed twins are |

No cards and no effects index: a leftover module gets its nouns in a table.

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing payments, Telegram or Meta in the product | [worker-api](../worker-api/CONTEXT.md), the cluster table | the Worker's webhooks and services |
| changing the kernel's payment or intake ports | [CONTEXT.md](CONTEXT.md) | these crates implement them |
