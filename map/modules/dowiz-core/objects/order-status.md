---
type: object
cluster: dowiz-core
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-core/src/order_machine.rs
description: live - `OrderStatus`, its twelve members, the allowed transitions and the predicates over them
---

# Order status

`OrderStatus`: where an order is in its life, a closed set whose transitions are a table and whose forbidden
transitions are errors.

## Why this shape

State is replayed from transitions, never written, and an illegal step returns `Err` instead of doing nothing
(`crates/dowiz-core/src/order_machine.rs:171-176`). Questions about a status (`took_money`, `is_active`) live
beside the enum because nine hand-written copies of "which statuses count" each missed a member
(`crates/dowiz-core/src/order_machine.rs:81-91`).

## Shape

- `pub enum OrderStatus`, twelve members: `crates/dowiz-core/src/order_machine.rs:14`
- wire strings, `PENDING` to `COMPENSATED_REFUND`: `from_str`, `as_str`
  (`crates/dowiz-core/src/order_machine.rs:35`, `:53`)
- `is_terminal`, `took_money`, `is_active`: `crates/dowiz-core/src/order_machine.rs:70`, `:92`, `:102`
- the transition table `allowed_next`: `crates/dowiz-core/src/order_machine.rs:112-128`. `Scheduled` is a scaffold
  with no way in or out
- `assert_transition`, `fold_transitions`: `crates/dowiz-core/src/order_machine.rs:173`, `:201`
- the graph self-check pinned to `FSM_GOLDEN_SIGNATURE`: `crates/dowiz-core/src/order_machine.rs:547`, `:578`

## Connected to

- **owned by:** [kernel-order](../../money-and-cart/objects/cart/kernel-order.md), whose `status` it is
- **generated into:** [vocab](../../ui-lib/objects/vocab.md) for the browser
- **looks like but is not:** `EventKind` in `dowiz-hub` ([event-kind](../../dowiz-hub/objects/event-kind.md)), the
  log's envelope; `ReservationStatus` ([reservation](reservation.md))

## If you change this

- **Hits:** a new member or edge changes the golden signature (the self-check test fails until it is re-pinned),
  the generated `workers/api/public/lib/vocab.js` (`tools/gates/vocab.sh`), and the word and colour each app must
  have for a status (`tools/gates/vocabulary.sh`). The strings are stored in every order's JSON in every venue's
  log: a renamed string makes old orders unparseable. Deployed callers by path: the refund command, the courier
  run, the rebuild, and the hub's order gluing ([consumers](../effects/consumers.md), row `order_machine`); most
  deployed code reaches it through `json_api`.
- **Does not hit:** reservations, which have their own machine.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api`, `dowiz-hub` | decide and check transitions |
| every `ui-*` module | reads the generated copy |

## See

- Source: [order_machine.rs](../../../../crates/dowiz-core/src/order_machine.rs)
