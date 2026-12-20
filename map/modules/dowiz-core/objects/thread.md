---
type: object
cluster: dowiz-core
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-core/src/thread.rs
description: live - a message thread: an append-only log ordered by per-sender sequence, merged without a clock
---

# Thread

A thread: the messages between the parties to an order, as a log two offline devices can merge to the same order.

## Why this shape

Order comes from a sender-assigned sequence with ties broken by sender, not from a clock, because phones disagree
about time; `sent_at_ms` is for display only (`crates/dowiz-core/src/thread.rs:9-18`). No presence, no receipts
beyond a read mark the reader wrote, no ranking of participants (`crates/dowiz-core/src/thread.rs:22-26`).
Sending is out of scope: this module builds and merges a log (`crates/dowiz-core/src/thread.rs:28-30`).

## Shape

- `pub enum Party { Customer, Venue, Courier, System }`: `crates/dowiz-core/src/thread.rs:39`
- `pub enum Body { Text(String), Read { through_seq } }`: `crates/dowiz-core/src/thread.rs:82`
- `MAX_TEXT_BYTES = 4096`: `crates/dowiz-core/src/thread.rs:94`
- `pub struct Message { id, from, seq, sent_at_ms, body }`; `id` is the idempotency key:
  `crates/dowiz-core/src/thread.rs:98`
- `pub struct Thread`, `pub enum ThreadError`: `crates/dowiz-core/src/thread.rs:112`, `:117`
- `validate`, `append`, `merge`, `next_seq`, `unread_for`, `last_text`, `compose`:
  `crates/dowiz-core/src/thread.rs:145`, `:160`, `:201`, `:222`, `:234`, `:256`, `:266`

## Connected to

- **owned by, as a transport:** the Worker's `social` module (`workers/api/src/social.rs`,
  `workers/api/src/social/inbox.rs`, `workers/api/src/social/party.rs`) and the thread routes
  (`workers/api/src/lib.rs:356`)
- **looks like but is not:** the courier chat signalled as `{t:"chat"}` on the socket; whether that chat is this
  type was not traced

## If you change this

- **Hits:** the three Worker files above and the thread routes in the `outreach` section of
  [routes](../../worker-api/effects/routes.md). The merge order is a rule both ends must share: a change makes
  stored threads read in another order.
- **Does not hit:** campaigns and push notifications, which are other rails.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | stores and serves threads |
| `ui-store`, `ui-admin` | show them; which files was not traced |

## See

- Source: [thread.rs](../../../../crates/dowiz-core/src/thread.rs)
