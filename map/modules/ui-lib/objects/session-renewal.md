---
type: object
cluster: ui-lib
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/lib/session-logic.js
description: live - `session-logic.js`, reading a token's expiry and renewing it before it ends while the page is open
---

# Session renewal

The renewer: every app's short access token is renewed in the background before it ends.

## Why this shape

A person mid-edit should not meet a 401. The rule is pure, with the clock, timers, visibility and the renewal call
injected, so tests prove it (`workers/api/public/lib/session-logic.js:1-5`). Nothing here trusts the token: its
payload is read only to know when to ask again; the hub re-derives authority on every request
(`workers/api/public/lib/session-logic.js:7-9`).

## Shape

- `RENEW_AHEAD_MS` (2 h), `RENEW_EVERY_MS` (5 min): `workers/api/public/lib/session-logic.js:14`, `:16`
- `claimsOf(jwt)`, `expOf`, `roleOf`, `venueOf` (reads `active_location_id`):
  `workers/api/public/lib/session-logic.js:25`, `:37`, `:41`, `:43`
- `dueToRenew(jwt, nowMs, ahead)`: `workers/api/public/lib/session-logic.js:46`
- `createRenewer({ token, renew, now, visible, every, ahead })` with `tick`, `start`, `stop`; one renewal at a
  time, only while visible: `workers/api/public/lib/session-logic.js:54-69`
- `renew` is each app's own call; this module does not know the refresh routes

## Connected to

- **joins:** [principal](../../worker-api/objects/principal.md): the field names `exp`, `role` and
  `active_location_id` are the Worker's `Claims`
- **looks like but is not:** authorisation; a forged payload changes only when the browser asks again

## If you change this

- **Hits:** every signed-in app: `ui-courier` 2 files, `ui-room` 2, `ui-admin` 1, `ui-platform` 1
  ([consumers](../effects/consumers.md), row `lib/session-logic.js`). If the Worker renames a claim, `expOf` or
  `venueOf` return null and renewal silently stops; no gate found in this audit ties the two.
- **Does not hit:** the storefront's customer token: `ui-store` does not import this module.

## Surfaces

| Surface | Role |
|---|---|
| `ui-admin`, `ui-room`, `ui-courier`, `ui-platform` | start a renewer |

## See

- Source: [session-logic.js](../../../../workers/api/public/lib/session-logic.js)
