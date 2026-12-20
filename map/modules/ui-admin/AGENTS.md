# ui-admin: module map

One module map of the [general map](../../AGENTS.md). The console: the owner's app, which kitchen staff also
enter with a narrower view, in `workers/api/public/admin/`. Universe: live, static assets of the Worker. Read at
commit `27694a89` on 2026-12-20: 269 files, 178 scripts, 76 tests, 12 stylesheets.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | the five tabs, every script group by screen, the naming pattern of a screen's files |
| [objects/](objects/_index.md) | cards: the console's core (one fetch wrapper, one freshness rule), the staff view |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in the console": what it hits |

Money shown in the console (analytics, finance, payroll, margin) reads the server's sums; the money nouns are
carded in [money-and-cart](../money-and-cart/AGENTS.md).

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| adding a screen or a row under "More" | [staff-view](objects/staff-view.md), then [CONTEXT.md](CONTEXT.md) | the test that fails on a row without an access line |
| changing how the console asks the hub, signs in, caches or shows a notice | [console-core](objects/console-core.md) | the card's Hits |
| looking for the script of a screen | [CONTEXT.md](CONTEXT.md) | its row |
| changing a route the console calls | [route-table](../worker-api/objects/route-table.md) | the route's row |
| changing words | [language-set](../ui-lib/objects/language-set.md) | [effects/CONTEXT.md](effects/CONTEXT.md), the words row |
