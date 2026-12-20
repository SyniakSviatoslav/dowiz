# worker-api: how to walk it

One job: show a request's path through the Worker, and name the fourteen clusters with their entry files. Paths in
this file are under `workers/api/src/` unless they start with another folder.

## A request's path

1. `main` (`workers/api/src/lib.rs:138`) installs the venue id scheme, opens a trace, and calls `route`.
2. `route` (`workers/api/src/lib.rs:302`) serves `/` by Host, reads the clock ONCE into `Req { now_ms }`, and
   dispatches the table built by `router` (`workers/api/src/lib.rs:324`).
3. Every converted route goes through `edge::run` (`workers/api/src/edge.rs:291`), which turns the platform's
   request into a `Call` and its context into a `Ctx`.
4. A handler authenticates (`auth::authenticate`, `workers/api/src/auth.rs:558`), finds its venue as a `Place`
   (`workers/api/src/hubstore.rs:66`), and either works through `hubstore` or, for a route written
   `routed(Kind::X)`, is run whole inside the venue's Durable Object (see
   [processes/run-in-venue-object](processes/run-in-venue-object.md)).
5. `harden` (`workers/api/src/lib.rs:212`) sets the security headers on every answer; a 500 is recorded by
   `errlog` (`workers/api/src/lib.rs:176-183`).

The scheduled entry is `scheduled` (`workers/api/src/lib.rs:663`); venue timed work runs in object alarms
(`workers/api/src/cron.rs`, `workers/api/src/hubdo.rs:297`).

## The fourteen clusters

Membership is the path table `CLUSTERS` in `map/_tools/consumers.py`; sizes and inbound files are in
[effects/clusters.md](effects/clusters.md), routes in [effects/routes.md](effects/routes.md).

| Cluster | Files (test) | Routes | Entry files | What |
|---|---|---|---|---|
| `edge` | 67 (23) | 17 | `lib.rs`, `routes_table/dispatch.rs`, `edge.rs`, `wire.rs`, `body.rs`, `auth.rs`, `accounts.rs`, `identity_store.rs`, `idempotency/`, `rail.rs`, `services/identity/` | the route table, the seam, tokens and sign-in, idempotency, the outbound circuit breaker |
| `venue-object` | 144 (43) | 4 | `hubdo.rs`, `hubdo/`, `hubstore.rs`, `scheme.rs`, `fold.rs`, `outbox.rs`, `cron.rs`, `live.rs`, `rebuild.rs`, `cloud.rs`, `platform_store.rs`, `quarantine.rs`, `witness/` | the Durable Object per venue, image load and save, projections, the outbox, sockets, off-site copy |
| `orders` | 97 (38) | 45 | `storefront.rs`, `owner.rs`, `command/` (place, advance, amend, assign, sitting, transfer, floor, kitchen_ack, aggregator), `services/orders/`, `exceptions.rs`, `print_rail.rs`, `bell_route.rs`, `live_eta.rs` | placing an order and its life after; the room's order routes; printing |
| `pay` | 32 (16) | 4 | `command/pay/`, `command/refund/`, `command/till.rs`, `command/tips.rs`, `stripe.rs`, `wallet.rs` | payments, refunds, the cash drawer, Stripe, the wallet journal |
| `ordering` | 18 (6) | 5 | `services/ordering/` | pricing, fulfilment, promo codes, rates, tax: mapped in [money-and-cart](../money-and-cart/AGENTS.md) |
| `fiscal` | 67 (28) | 7 | `fiscal/`, `ebills/` | fiscal documents, receipts, the eBills sender and queue |
| `catalogue` | 49 (23) | 20 | `catalog_edit.rs`, `catalog_history.rs`, `recipe.rs`, `services/catalogue/` | menu edits and their journal, recipes, import, media |
| `customers` | 69 (22) | 27 | `services/customers/`, `services/loyalty/`, `privacy.rs` | the customer list and card, consent, forgetting, taste, stamp card, privacy notices |
| `outreach` | 85 (38) | 32 | `notify.rs`, `channels.rs`, `social.rs`, `services/campaigns/`, `services/engagement/posts.rs` | push and message rails, WhatsApp and Instagram, threads, campaigns, posts |
| `assist` | 49 (19) | 23 | `assist.rs`, `mcp.rs`, `integrations.rs`, `learn.rs`, and `ai.rs`, `assist.rs`, `voice.rs` under `services/engagement/` | the assistant, the MCP server, voice, lessons, integration status |
| `booking` | 19 (8) | 11 | `booking.rs`, `booking/` | reservations, entry passes, the floor plan |
| `courier` | 28 (10) | 15 | `courier.rs`, `eta.rs`, `services/courier/` | the courier's shift, the delivery estimate, roster and invites |
| `back-office` | 114 (52) | 36 | `services/operations/`, `services/analytics/`, `services/finance.rs` | stock, supplies, preps, waste, payroll, analytics, the month's net |
| `platform` | 23 (6) | 23 | `platform.rs`, `platform_admins.rs`, `bootstrap.rs`, `waitlist.rs`, `version.rs`, `errlog.rs`, `otel.rs`, `services/venue/` | creating venues, administrators, the waiting list, the venue's own record and settings, tracing |

Two placements are choices of the table, not facts of the code: `owner.rs` (1,471 lines) mixes order, product and
dashboard routes and sits in `orders`; `services/venue/` sits in `platform`.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `storefront` | the module with the menu and order routes (`storefront.rs`) | the app in `workers/api/public/store/` |
| `owner` | `owner.rs`, the owner's day of service | an owner as a principal (`auth::Principal::Owner`) |
| `assist` | `assist.rs` at the top | `services/engagement/assist.rs`, the two doors and retrieval |
| `courier` | `courier.rs`, the shift | `services/courier/`, roster and invites |
| `platform` | `platform.rs`, routes | `platform_store.rs`, the platform's own images, in `venue-object` |
| `command` | `command/`, the order commands' rules | `hubdo/command.rs`, the relay that runs a whole request in the object |
| `quarantine` | `quarantine.rs`, records this build cannot read | `dowiz_hub`'s quarantine of records whose CRC fails |
| `route` | `lib.rs` `route`, the Worker's router | `hubdo/route.rs`, the object's own router (`workers/api/src/hubdo/route.rs:15`) |

## Check

`python3 -I map/_tools/consumers.py` regenerates the two lists; `python3 -I map/_tools/links.py` exits 0.
