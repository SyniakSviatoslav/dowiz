---
type: object
cluster: ui-store
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/store/verify.js
description: live - the receipt's price certificate: a Merkle path from one dish's price to the venue's published root, checked in the browser
---

# Price proof

The price proof: a QR on a receipt line that anyone can check, offline, against the root the venue published.

## Why this shape

The venue publishes an RFC 9162 Merkle root over every dish's price in its manifest; a receipt line carries the
dish id, the price, its leaf index, the leaf count, the root and the sibling hashes. The page climbs the path in
the browser with a wasm reader, so the check needs no network; with a network it also compares the root with the
live manifest and says whether it is signed (`workers/api/public/store/verify.js:1-9`).

## Shape

- leaf: `sha256(0x00 ‖ field(id) ‖ field(price i64 LE))`, in id byte order
  (`workers/api/src/hubdo/publish/root.rs:2-4`, `workers/api/public/store/verify.js:37`)
- producer side in the browser: `pricesOf(fragment)`, `certFor`, `encodeCert`, `verifyLink`
  (`workers/api/public/store/verify.js:18`, `:63`, `:57`, `:77`)
- checker: `readCert`, `verifyWith`, `loadReader('/store/verify.wasm')`, `boot`
  (`workers/api/public/store/verify.js:80`, `:93`, `:118`, `:133`)
- `verify.wasm` is committed, built from `crates/dowiz-hub-wasm` with the feature `verify`
  (`crates/dowiz-hub-wasm/verify.sh:42-52`)
- the signature, when the venue key is installed, is ML-DSA-65
  (`workers/api/src/hubdo/publish/root.rs:12-15`)

## Connected to

- **joins:** [published-menu](published-menu.md), which carries the root;
  [pq-primitives](../../dowiz-core/objects/pq-primitives.md) for the signature
- **three implementations of one tree:** `einstore::merkle` (normative Rust), the Worker's reader over `sha2`
  (`workers/api/src/hubdo/publish/root.rs:8-10`), and `verify.js` with `verify.wasm`

## If you change this

- **Hits:** receipts already printed carry certificates in the old encoding. The Worker's tree is pinned to the
  gate fixture `crates/dowiz-hub-wasm/fixtures/verify.expected` (`workers/api/src/hubdo/publish/root.rs:9-10`),
  and `verify.test.mjs` drives the browser side against the gate fixtures. Rebuild and commit `verify.wasm` with
  its `.src` digest file when the reader's sources change.
- **Does not hit:** pricing: the proof shows a price was published, it does not compute one.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | computes and signs the root |
| `ui-store` | makes certificates (`order-proof.js`) and checks them (`verify.html`) |

## See

- Source: [verify.js](../../../../workers/api/public/store/verify.js), [root.rs](../../../../workers/api/src/hubdo/publish/root.rs)
