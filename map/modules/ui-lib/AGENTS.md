# ui-lib: module map

One module map of the [general map](../../AGENTS.md). `workers/api/public/lib/` is the browser code every app
shares: money, the language set, the generated vocabulary, the socket, the offline queue, the components.
Universe: live, deployed as static assets of the Worker (`workers/api/wrangler.toml:111-112`). Read at commit
`27694a89` on 2026-12-20: 37 scripts directly in `lib/` plus the components in `lib/ui/`.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | every script in one table, by what it is for; which have a twin in Rust |
| [objects/](objects/_index.md) | cards for the scripts that carry a shape from the server or a rule shared with it |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X in `lib/`": what it hits |
| [effects/consumers.md](effects/consumers.md) | generated: for each script, the files of other modules that name its path |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing order statuses, kinds or currencies in the browser | [vocab](objects/vocab.md) | the card: the file is generated, edit the kernel |
| adding or removing a language | [language-set](objects/language-set.md) | the card's Hits |
| changing how money is shown or converted in the browser | [browser-money](../money-and-cart/objects/money/browser-money.md) | that card |
| changing live updates or the console's stored queue | [live-socket](objects/live-socket.md), [replica](objects/replica.md) | the card's Hits |
| changing offline writes | [outbox](objects/outbox.md) | the card's Hits |
| changing sign-in renewal | [session-renewal](objects/session-renewal.md) | the card's Hits |
| changing a shared component | [ui-components](objects/ui-components.md) | the card's Hits |
| adding a script any app imports | [effects/CONTEXT.md](effects/CONTEXT.md), the service worker row | the gate it names |
