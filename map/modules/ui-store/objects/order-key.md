---
type: object
cluster: ui-store
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/store/order-key.js
description: live - the storefront's idempotency key: one per basket attempt, so a retried tap is not a second order
---

# Order key

The order key: the `Idempotency-Key` the storefront sends with a placement, minted at the tap and kept until the
answer.

## Why this shape

A customer on a weak connection whose response is lost retries, and without a key that was a second order: a
second stock reservation, kitchen ticket and courier (`workers/api/public/store/order-key.js:3-11`). One key per
basket ATTEMPT: the same body carries the same key; a different body gets a new key, because the Worker refuses a
reused key with another body (`workers/api/public/store/order-key.js:13-18`).

## Shape

- `keyFor(keys, body, mint)`: the same key while `body` is the same exact JSON string
  (`workers/api/public/store/order-key.js:25-33`)
- `answered(keys)`: forget the key once an order was answered (`workers/api/public/store/order-key.js:36`)
- `settle(keys, status)`, `defaultMint()`: `workers/api/public/store/order-key.js:46`, `:55`
- pure: state and the minting function are handed in

## Connected to

- **joins:** the Worker's idempotency rules (`workers/api/src/idempotency/`);
  [storefront-journey](../../money-and-cart/objects/cart/storefront-journey.md), where the placement is sent
- **looks like but is not:** [outbox](../../ui-lib/objects/outbox.md), which queues a write for later; the
  storefront does not queue an order

## If you change this

- **Hits:** the key is tied to the exact body string, so any change that reorders or reformats the body between
  two taps makes the second tap a new order. `checkout.js` is the caller.
- **Does not hit:** the room, courier and console apps, which mint their own keys.

## Surfaces

| Surface | Role |
|---|---|
| `ui-store` | mints and sends |
| `worker-api` | answers the first call's response to a repeat |

## See

- Source: [order-key.js](../../../../workers/api/public/store/order-key.js)
