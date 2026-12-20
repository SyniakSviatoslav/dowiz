---
type: object
cluster: edge
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/src/body.rs
description: live - `body::parse` and `strict`, the one way a handler reads a JSON body, so unknown fields are refused
---

# Request body

The request body rule: a handler reads its JSON through `body::parse` or `body::strict`, never `req.json()`.

## Why this shape

The platform's `Request::json` reads only a struct's declared fields off a JS object, so
`deny_unknown_fields` was inert and a misspelt field answered ok and changed nothing, while native tests refused
the same body (`workers/api/src/body.rs:1-11`). Reading the text and parsing with `serde_json` makes the Worker
do what the tests prove (`workers/api/src/body.rs:13-17`).

## Shape

- `from_text`, `from_text_at`: `workers/api/src/body.rs:25`, `:64`
- `trait Body`: `workers/api/src/body.rs:33`
- `parse(req)`, `strict(req)` (a 400 naming the fault): `workers/api/src/body.rs:84`, `:91`
- each route's body is a struct beside its handler, usually with `#[serde(deny_unknown_fields)]`

## Connected to

- **joins:** [route-seam](route-seam.md): `Call` implements `Body`
- **guarded by:** `tools/gates/strict-body.sh` (no `.json(` on a request in a handler) and
  `tools/gates/body-fields.mjs` (every key a browser sender may put in a body, against the struct that parses it)

## If you change this

- **Hits:** a field added to or removed from a body struct is a wire change: a browser sender still sending the
  old key gets a 400 where the struct denies unknown fields, and a silent drop where it does not.
  `tools/gates/body-fields.mjs` reports both. The browser's offline write queue (`workers/api/public/lib/outbox.js`) holds bodies written
  earlier; whether a queued body survives a struct change was not checked.
- **Does not hit:** answers: `Reply::from_json` shapes are not checked by these gates.

## Surfaces

| Surface | Role |
|---|---|
| every `ui-*` module | sends the bodies |
| `gates-deploy` | holds the two gates |

## See

- Source: [body.rs](../../../../workers/api/src/body.rs)
