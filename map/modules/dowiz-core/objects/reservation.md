---
type: object
cluster: dowiz-core
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-core/src/reservation.rs
description: live - the table booking state machine, its policy and its request check
---

# Reservation

A reservation: a promise about a table, with eight states and a venue-supplied policy.

## Why this shape

Built to the order machine's rules: forbidden transitions are errors, state is a fold, and the decision path has
no clock (`now_min` is an argument) (`crates/dowiz-core/src/reservation.rs:7-15`). It ranks nobody: a no-show is
recorded against the reservation, never the guest, and it holds no money
(`crates/dowiz-core/src/reservation.rs:19-26`).

## Shape

- `pub enum ReservationStatus`: `Requested`, `Confirmed`, `Seated`, `Completed`, `Declined`, `CancelledByGuest`,
  `CancelledByVenue`, `NoShow` (`crates/dowiz-core/src/reservation.rs:42`)
- `allowed_next`, `assert_transition`, `fold_transitions`: `crates/dowiz-core/src/reservation.rs:130`, `:270`, `:296`
- `pub struct BookingPolicy { min_party, max_party, horizon_min, free_cancel_min }` and its defaults (1, 20, sixty
  days, 120 minutes): `crates/dowiz-core/src/reservation.rs:314-331`
- `pub struct ReservationRequest`, `validate_request`: `crates/dowiz-core/src/reservation.rs:345`, `:359`
- `cancellation_is_free`, `is_no_show`: `crates/dowiz-core/src/reservation.rs:390`, `:403`
- `pub enum ReservationError`: `crates/dowiz-core/src/reservation.rs:207`

## Connected to

- **joins:** [entry-pass](entry-pass.md), the QR claim for one reservation; `dowiz_hub::tables`, the floor
- **owned by, as a transport:** the Worker's `booking` cluster (`workers/api/src/booking.rs`)
- **looks like but is not:** [order-status](order-status.md)

## If you change this

- **Hits:** the Worker's booking routes (`workers/api/src/booking.rs` and `covers.rs`, `create.rs`, `floor.rs`,
  `guest.rs`, `pass.rs` under `workers/api/src/booking/`) and `crates/dowiz-hub/src/tables.rs`. Status strings are
  stored with each booking. The browser repeats slot and guest rules in `workers/api/public/lib/booking-time.js`
  and `workers/api/public/lib/booking-guest.js`; whether a gate ties those to this file was not checked.
- **Does not hit:** orders and money.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | the booking routes |
| `ui-store`, `ui-admin` | book and manage through those routes |

## See

- Source: [reservation.rs](../../../../crates/dowiz-core/src/reservation.rs)
