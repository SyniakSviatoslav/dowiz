---
type: object
cluster: edge
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/src/auth.rs
description: live - `Claims` in a signed token and `Principal`, the caller after the live state behind the token was checked
---

# Principal

`Principal`: who is calling, after the token's signature AND the live state behind it were verified.

## Why this shape

Two types on purpose. `Claims` is what the token says; `Principal` is what is true now, built by `authenticate`,
which checks session revocation and expiry while building it, so a handler holding one knows it is live
(`workers/api/src/auth.rs:432-446`, `:557`).

## Shape

- `pub enum Claims`, tagged by `role`: `workers/api/src/auth.rs:102`
- `pub enum Principal { Owner, Courier, Customer, Staff }`: `workers/api/src/auth.rs:432`. A customer principal is
  per order; staff carry `caps`
- `sign`, `verify`: `workers/api/src/auth.rs:220`, `:233`; `bearer`, the header reader: `workers/api/src/auth.rs:276`
- `authenticate`, `authenticate_token` (a socket carries the token as a subprotocol), `principal_at`:
  `workers/api/src/auth.rs:558`, `:575`, `:540`
- `staff_caps`, the signed list narrowed by the roster: `workers/api/src/auth.rs:450`
- `room_admits`, `room_admits_any`, `belongs_to`: `workers/api/src/auth.rs:464`, `:486`, `:512`
- passwords and opaque secrets: `hash_password`, `verify_password`, `needs_rehash`, `hash_opaque`, `verify_opaque`
  (`workers/api/src/auth.rs:325`, `:334`, `:349`, `:382`, `:390`)
- `slide`, the sliding session expiry: `workers/api/src/auth.rs:80`

## Connected to

- **joins:** `dowiz_hub::caps` for the capability set; [place](place.md) for the venue; the platform object's
  identity and session records (`workers/api/src/identity_store.rs`)
- **looks like but is not:** `owner.rs`, a route module

## If you change this

- **Hits:** every protected route. `Claims` is a wire shape inside tokens already issued: a renamed field
  invalidates live sessions. The browser reads `exp`, `role` and `active_location_id` out of the token to renew it
  before it ends (`workers/api/public/lib/session-logic.js:25-43`); the socket sends it as a subprotocol
  (`workers/api/public/lib/live.js`).
- **Does not hit:** public storefront routes that take a slug and no token.

## Surfaces

| Surface | Role |
|---|---|
| every Worker cluster | calls `authenticate` |
| `ui-lib` | stores and sends the token |

## See

- Source: [auth.rs](../../../../workers/api/src/auth.rs)
