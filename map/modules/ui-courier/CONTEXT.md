# ui-courier: how to walk it

One job: name the courier app's parts. Paths are under `workers/api/public/courier/`. One job is on screen at a
time, and every status change is the server's answer: the file holds no ordered list of statuses
(`workers/api/public/courier/app.js:1-3`).

## Scripts

| Script | Lines | What |
|---|---|---|
| `app.js` | 1,307 | state, network, event wiring, the GPS watch, the task poll |
| `screens.js` | 216 | every screen as a pure function, data in and markup out, built from `lib/ui`; rendered in node by `screens.test.mjs`; its element ids are a CONTRACT bound by `app.js` and driven by the e2e journeys (`workers/api/public/courier/screens.js:1-12`) |
| `i18n.js` | | the words |
| `mcp.js` | | the "Agents (MCP)" sheet |
| `sw.js` | | the courier's own service worker, so the app reopens with no network (`workers/api/public/courier/sw.js:1-9`) |

## Routes it calls

Under `/api/courier/`: `auth/login`, `auth/claim`, `auth/refresh`, `shift`, `tasks`, `orders/:id/accept` and
`pickup` (and further order actions), `position`, `earnings`, `history`, `assist`, `mcp`; read from the strings in
`app.js`, not from each call site. The Worker registers 16 lines naming `courier/` in `workers/api/src/lib.rs`;
the full list is in [routes](../worker-api/effects/routes.md).

## Timers

The task poll re-arms every 12 s on shift and 60 s off it (`workers/api/public/courier/app.js:1267`); a position
is sent no more often than every 10 s or 20 m (`workers/api/public/courier/app.js:419`).

## What it keeps on the phone

| Where | What |
|---|---|
| `localStorage` | the token `dw_c_jwt`, the refresh token `dw_c_rt`, the theme, the last task list with its time, kept at most 12 hours (`workers/api/public/courier/app.js:58-79`) |
| IndexedDB | taps the network never carried, through `lib/outbox.js` |
| the service worker's cache | the shell |

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `api`, `tapped` | the courier's own wrappers inside `app.js` | `room/net.js` and `admin/core.js`, the same idea written separately |
| `screens.js` | pure markup functions | `kit/screens/`, a folder of screen modules; `room/screens.js` |
| `apps/courier` | not this: a Rust crate, leftover | this module is the deployed courier app |

## Check

`python3 -I map/_tools/links.py` exits 0.
