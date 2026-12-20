# watch: how to walk it

One job: name the watcher's parts. Paths are under `workers/watch/`.

## Why it exists

Bot protection on the production zone answers requests from GitHub's runners with a challenge, so no
GitHub-hosted probe can see production. This Worker probes from inside Cloudflare, and GitHub watches THIS Worker
on an address outside the zone. It is independent on purpose: no code shared with `workers/api`, no binding to
it, its own cron and its own Durable Object, so it still runs and says so when the main Worker is broken (the
header comment of `workers/watch/wrangler.toml`).

## Source files

| File | Lines | What |
|---|---|---|
| `src/index.js` | 72 | the cron tick and the HTTP answers |
| `src/probes.js` | 91 | the targets of one tick and the verdict on one answer; see [probe-target](objects/probe-target.md) |
| `src/fold.js` | 50 | pure: what changed this tick, and what `/status` says; stale after three missed ticks (`workers/watch/src/fold.js:4-5`) |
| `src/state.js` | 81 | `WatchState`, one SQLite-backed Durable Object: the last result per target, the last tick, the last mail; written only on a change |
| `src/mail.js` | 45 | one plain-text mail per tick that has transitions; header values cleaned of line breaks (`workers/watch/src/mail.js:1-5`) |
| `src/evals.js` | 173 | the nightly evals' zone probes, run here in three Durable Object alarm phases to fit the free plan's subrequest budget (`workers/watch/src/evals.js:12-15`) |
| `src/boot-files.js` | 5 | GENERATED: the storefront's six largest boot files |
| `scripts/boot-files.mjs` | | writes `src/boot-files.js` |
| `test/` | | `watch.test.mjs`, `evals.test.mjs` |

## Endpoints

`GET /status`, `GET /healthz`, `GET /evals/latest`, `POST /evals/run` (`workers/watch/src/index.js:49-70`). Two
GitHub workflows read them: `.github/workflows/heartbeat-monitor.yml` and `.github/workflows/health-cron.yml`.

## Settings

In `workers/watch/wrangler.toml` `[vars]`: `WATCH_DOMAIN`, `WATCH_VENUES` (the venue slugs probed),
`EXTRA_TARGETS`, `EVALS_AT`, `EVALS_HOSTS`, `WATCH_URL`, the mail addresses. Cron: every five minutes. One
`send_email` binding to one verified destination.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `fold.js` | folds a tick's results into transitions | `workers/api/src/fold.rs`, folding a venue's events; `admin/fold.js` |
| `state.js` | the watcher's Durable Object | `store/state.js`, the storefront's state, which is also one of the six boot files listed here |
| `/healthz` | the WATCHER's own health: red when its last tick is stale | the main Worker's `/healthz`, which the watcher probes |
| `tools/live-checks/health.sh` | the box-side copy of the same rows (`workers/watch/src/probes.js:1-2`) | this module's `probes.js` |

## Check

`python3 -I map/_tools/links.py` exits 0.
