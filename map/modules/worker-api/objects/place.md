---
type: object
cluster: venue-object
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/src/hubstore.rs
description: live - `Place`, which venue's object a request is about, and the constructors that decide it
---

# Place

`Place`: the venue a request acts on, as the object namespace plus the venue's location id.

## Why this shape

Choosing the venue is the tenant boundary, so it is one type with named constructors, each saying where the venue
came from. A token's claim only picks which object to ask; whether the caller may see the answer is re-derived from
membership on every request (`workers/api/src/hubstore.rs:60-65`). The object's name is always the location id,
never the slug (`workers/api/src/hubstore.rs:95`).

## Shape

- `pub struct Place { ns, venue, edit }`, `pub struct Edited`: `workers/api/src/hubstore.rs:66`, `:76`
- `Place::of(req, ctx, venue)`: `workers/api/src/hubstore.rs:101`
- `Place::of_any(req, ctx)`, by the token's claim, else the Host: `workers/api/src/hubstore.rs:132`
- `Place::of_slug(ctx, slug)`, for public routes: `workers/api/src/hubstore.rs:183`
- `Place::of_authorised(ctx, location_id)`, after membership was checked: `workers/api/src/hubstore.rs:214`
- `by(who)`, the staff id for the menu's edit journal: `workers/api/src/hubstore.rs:219`
- `must_be(authorised)`, a refusal when a request names two venues: `workers/api/src/hubstore.rs:235`
- `slug_of_host`, the venue a subdomain names: `workers/api/src/hubstore.rs:266`
- the loaders that take a `Place`: `load`, `load_catalog`, `load_settings`, `load_stock`, `with_catalog`,
  `load_table`, `with_table`, `load_log`, `with_log` (`workers/api/src/hubstore.rs:436`, `:513`, `:539`, `:615`,
  `:641`, `:909`, `:916`, `:895`, `:901`)

## Connected to

- **joins:** [venue-object](venue-object.md), [principal](principal.md)
- **looks like but is not:** `storefront::place_at` and `Kind::Place`, which PLACE an order

## If you change this

- **Hits:** every route that touches venue data; a constructor that resolves the venue differently changes which
  tenant a request reads. Address aliases (one business on two addresses) are resolved under it
  (`workers/api/src/hubstore/aliases.rs`, list `SLUG_ALIASES` in `workers/api/wrangler.toml`).
- **Does not hit:** who the caller is: that is [principal](principal.md). A `Place` built from a claim is not an
  authorisation.

## Surfaces

| Surface | Role |
|---|---|
| every Worker cluster | builds one per request |

## See

- Source: [hubstore.rs](../../../../workers/api/src/hubstore.rs)
