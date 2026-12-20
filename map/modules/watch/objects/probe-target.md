---
type: object
cluster: watch
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/watch/src/probes.js
description: live - a probe target: one production address the watcher asks each tick, judged up, down or challenged by one rule
---

# Probe target

A probe target: a named production address, a kind, and the verdict on its last answer.

## Why this shape

"Up" is one rule for every target: the expected status, the expected body, and no `cf-mitigated` header. A
challenge is CHALLENGED, never up: a monitor that could not see the service has not seen it up
(`workers/watch/src/probes.js:4-6`).

## Shape

- targets per tick, built from settings: the platform's `/healthz`, and for each watched venue its `/healthz`,
  its storefront root, `/api/public/locations/<slug>/menu` and `/api/public/locations/<slug>/eta`
  (`workers/watch/src/probes.js:11-21`); extra `name=url` pairs as `healthz` kind
  (`workers/watch/src/probes.js:22-25`)
- `judge(kind, code, headers, body)` (`workers/watch/src/probes.js:39-60`):
  - `healthz`: status 200 and the body is exactly `ok`
  - `store`: 200, an HTML content type, and a `content-security-policy` header present
  - `menu`: 200 and at least one dish under `categories[].products[]`
  - `quote`: 200 and the body contains `"range"`
- a transition (a status differing from the stored one) is what mails; a target first seen up is a baseline, not
  news (`workers/watch/src/fold.js:7-16`)

## Connected to

- **reads:** the main Worker's public answers: [route-table](../../worker-api/objects/route-table.md);
  [delivery-estimate](../../dowiz-core/objects/delivery-estimate.md) for the `eta` route
- **a second copy of:** the rows of `tools/live-checks/health.sh`, kept as the box-side copy by hand

## If you change this

- **Hits:** the four answers above are a contract with the watcher. Removing the storefront root's CSP header,
  changing `/healthz`'s body from `ok`, renaming `categories` or `products` in the public menu, or dropping
  `range` from the estimate's answer each turn a target DOWN and send a mail. The menu target reads the Worker's
  route, not the published menu. A change to `judge` should be made in `tools/live-checks/health.sh` too.
- **Does not hit:** anything in the main Worker: the watcher only reads.

## Surfaces

| Surface | Role |
|---|---|
| `watch` | asks and judges |
| `worker-api` | answers |
| `gates-deploy` | `tools/live-checks/health.sh`, the same rows from the box |

## See

- Source: [probes.js](../../../../workers/watch/src/probes.js), [fold.js](../../../../workers/watch/src/fold.js)
