---
type: object
cluster: ui-lib
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/lib/live.js
description: live - `live()`, one WebSocket to the venue's object that slows an app's poll and never replaces it
---

# Live socket

`live()`: the browser's socket to the hub, which tells an app WHEN to ask, not what the answer is.

## Why this shape

A socket fails for reasons an app cannot fix, so it never replaces the poll: the caller keeps its interval, and
while the socket is healthy `due()` says "not yet" (`workers/api/public/lib/live.js:8-14`). The token travels as a
subprotocol because a browser cannot set a header on a WebSocket (`workers/api/public/lib/live.js:16-18`). A
half-open socket is noticed by pings: two unanswered close it (`workers/api/public/lib/live.js:28-42`).

## Shape

- `export function live({ token, onEvent, onState })`: `workers/api/public/lib/live.js:45`
- connects to `/api/live` with `['bearer', token]` (`workers/api/public/lib/live.js:58-64`)
- messages in: `{t:"event"}`, `{t:"moved"}`, `{t:"chat"}`; all three mean "ask"
  (`workers/api/public/lib/live.js:71-75`)
- the server's half writes them: `workers/api/src/hubdo/socket.rs:62`, `:84`; it answers `{"t":"ping"}` with a
  pong (`workers/api/src/hubdo/socket.rs:118`)
- states: `connecting`, `live`, `polling`, `off`

## Connected to

- **joins:** the Worker's venue object ([venue-object](../../worker-api/objects/venue-object.md));
  [replica](replica.md), which applies the events the console is sent
- **looks like but is not:** push notifications (`push.js`), which reach a closed app

## If you change this

- **Hits:** the message `t` values are a wire shape shared with `workers/api/src/hubdo/socket.rs`; a new kind the
  browser does not list is ignored silently. Importers: `ui-admin`, `ui-room`, `ui-courier`, `ui-store`
  ([consumers](../effects/consumers.md), row `lib/live.js`).
- **Does not hit:** correctness of what an app shows: an app that misses every event still polls.

## Surfaces

| Surface | Role |
|---|---|
| `ui-admin`, `ui-room`, `ui-courier`, `ui-store` | call `live()` |
| `worker-api` | the other end |

## See

- Source: [live.js](../../../../workers/api/public/lib/live.js)
