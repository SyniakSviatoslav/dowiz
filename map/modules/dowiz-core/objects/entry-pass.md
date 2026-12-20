---
type: object
cluster: dowiz-core
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-core/src/pass.rs
description: live - a reservation pass: five integers and a 16-byte keyed tag that fit in a QR code
---

# Entry pass

A pass: a short claim that a named reservation exists at a named venue for a named slot, which only that venue
can mint and check.

## Why this shape

A post-quantum signature is 3,309 bytes and the largest QR code holds 2,953, so a signature cannot ride in a QR;
a test asserts that against the crate's own constant. The verifier is the issuer (the venue's hub mints, the
venue's scanner checks), so a keyed tag is the right primitive (`crates/dowiz-core/src/pass.rs:8-23`). A pass
names no person and carries no personal data (`crates/dowiz-core/src/pass.rs:29-33`).

## Shape

- `pub struct PassClaims { venue, reservation, slot_min, party, nonce }`: `crates/dowiz-core/src/pass.rs:59`;
  `slot_min` is minutes since the epoch, the reservation's own unit
- `TAG_BYTES = 16`, `CLAIMS_BYTES = 34`, `QR_MAX_BINARY_BYTES = 2953`, `MIN_KEY_BYTES = 32`:
  `crates/dowiz-core/src/pass.rs:48`, `:51`, `:55`, `:146`
- the tag is SHAKE256 with the domain `dowiz/reservation-pass/v1`: `crates/dowiz-core/src/pass.rs:40-45`
- `issue(key, claims)`, `verify`, `PassWindow`, `encode`, `decode`, `PassError`:
  `crates/dowiz-core/src/pass.rs:164`, `:198`, `:176`, `:257`, `:292`, `:108`

## Connected to

- **joins:** [reservation](reservation.md); `pq::keccak` for the tag ([pq-primitives](pq-primitives.md))
- **owned by, as a transport:** `workers/api/src/booking.rs`, `workers/api/src/booking/pass.rs`
- **looks like but is not:** a session token (`workers/api/src/auth.rs`), which is HMAC-signed claims about a
  person

## If you change this

- **Hits:** the claim layout, the domain string and the encoding are in every pass already issued and shown on a
  guest's phone: a change invalidates them. The two Worker files above, and the scanner page that reads the QR
  (not traced).
- **Does not hit:** bookings themselves: a reservation exists without a pass.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | issues and verifies |
| `ui-store`, `ui-kit` | show the QR; `ui-kit` 1 file names the module |

## See

- Source: [pass.rs](../../../../crates/dowiz-core/src/pass.rs)
