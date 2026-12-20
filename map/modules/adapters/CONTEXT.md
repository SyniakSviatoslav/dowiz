# adapters: what they are and why they are leftover

## Why leftover

- The Worker's manifest links none of the three (`workers/api/Cargo.toml:29-36`).
- The deployed product has its own code for the same outside services: webhooks registered at
  `workers/api/src/lib.rs:394` (Stripe), `:535` (Telegram), `:548-549` (Meta).
- No job in `.github/workflows/ci.yml` tests them.

## Nouns

| Noun | Where | What |
|---|---|---|
| payment provider (Stripe) | `payment-adapters/src/stripe.rs` | implements the kernel's payment port; the crate re-exports the port's types (`payment-adapters/src/lib.rs:1-8`); by its manifest, HTTP through `ureq` and an HMAC check |
| inbound message | `intake-adapters/src/lib.rs`, `intake-adapters/src/telegram.rs` | turns a channel's message into the kernel's inbound record; by its header it never places an order itself |
| mesh node transport | `node/src/transport.rs`, `node/src/sync.rs` | `TcpTransport`, `StubTransport`, `MeshSync` (`node/src/lib.rs:1-5`); by its manifest, a hub transport over QUIC or TCP |

Read from manifests, `lib.rs` heads and file names.

## What still touches them

- depend on: `dowiz-kernel` by path (each manifest)
- named by text in: four files of `dowiz-core` (the ports they implement, such as
  `crates/dowiz-core/src/ports/payment_provider.rs`), two of `kernel`, and `workers/api/src/stripe.rs`
  ([modules](../../effects/modules.md), section `adapters`). The Worker's file names the crate in text; it does
  not link it.
- so: a change to the payment port in `dowiz-core` breaks `payment-adapters`' build, and nothing in CI shows it

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `payment-adapters`' Stripe | a leftover implementation of a kernel port | `workers/api/src/stripe.rs`, the deployed Stripe code |
| `node/` | a Rust crate for a mesh node | Node.js, which runs the browser tests and tools |
| `agent-adapters`, `llm-adapters` | in [agent-lane](../agent-lane/AGENTS.md) | these three |
