# watch: module map

One module map of the [general map](../../AGENTS.md). The watcher: a second, independent Worker named
`dowiz-watch` in `workers/watch/` that probes production every five minutes from inside Cloudflare and mails on a
change. Universe: live by its own manifest (`workers/watch/wrangler.toml`: name, cron, Durable Object); it is
deployed by hand with the command in that file's header, not by `tools/deploy/deploy.sh`. Whether the deployed
copy matches this tree was not checked. Read at commit `27694a89` on 2026-12-20: 11 files, plain JavaScript, no
build step.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | the seven source files, the endpoints, the settings |
| [objects/](objects/_index.md) | card: the probe target and its one rule for "up" |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X": what in the watcher notices, and what a change to the watcher hits |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing `/healthz`, the storefront root's headers, the public menu or the estimate route | [probe-target](objects/probe-target.md) | the card's Hits: the watcher will call it down |
| adding a venue to watch | [CONTEXT.md](CONTEXT.md), Settings | `WATCH_VENUES` |
| changing the storefront's largest boot files | [effects/CONTEXT.md](effects/CONTEXT.md), the boot files row | the generated list |
| changing a nightly evals collector | [effects/CONTEXT.md](effects/CONTEXT.md), the evals row | the watcher imports those modules as they stand |
