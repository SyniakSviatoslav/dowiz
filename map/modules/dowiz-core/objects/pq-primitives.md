---
type: object
cluster: dowiz-core
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-core/src/pq/mod.rs
description: live - `pq/`, ML-KEM-768, ML-DSA-65, Keccak, AES-GCM and the backup seal; three deployed callers, each behind a secret
---

# Post-quantum primitives

`pq/`: the crate's own implementations of FIPS 202, 203 and 204 and what is built on them, with no external
crates and all randomness supplied by the caller.

## Why this shape

Zero dependencies and caller-supplied randomness keep the core `no_std` and replayable; bit-exactness is checked
against vendored NIST vectors (`crates/dowiz-core/src/pq/mod.rs:1-8`, `:16-18`).

## Shape

- `keccak` (SHAKE), `kem` (ML-KEM-768), `dsa` (ML-DSA-65), `entropy`, `x25519`, `aes_gcm`, `hybrid`,
  `hybrid_signing`, `envelope`, `codesign`, `backup_seal`, `root_delegation`, `fractal`, `volume`: files under
  `crates/dowiz-core/src/pq/`
- wire types get serde derives only under the feature `json-api` (`crates/dowiz-core/Cargo.toml:15-19`)

## Connected to

Deployed callers found by path, each one conditional:

| Caller | Uses | Condition |
|---|---|---|
| `workers/api/src/cloud/seal.rs:26` | `backup_seal`: hybrid X25519 + ML-KEM-768, AES-256-GCM | on only when the var `BACKUP_SEAL_PK` is set; absent, the copy goes up unsealed and says so (`workers/api/src/cloud/seal.rs:11-14`) |
| `workers/api/src/hubdo/publish/root.rs:104` | `dsa`: an ML-DSA-65 signature over the published price root | only with the secret `VENUE_SIGN_SK`; without it the manifest is unsigned (`workers/api/src/hubdo/publish/root.rs:12-15`) |
| `crates/dowiz-hub/src/shred.rs:44` | `aes_gcm` | the hub's `shred` feature, off by default |
| `crates/dowiz-core/src/pass.rs:40` | `keccak::shake256` | always: the pass tag |

Whether either secret is installed in production was not checked. Session tokens are HMAC-SHA256, not this module
(`tools/gates/pq-words.sh:8`).

- **looks like but is not:** `kernel/src/pq/`, a shim over this module; `crates/einfile-sig-mldsa`, the signature
  crate the hub links for einfile documents

## If you change this

- **Hits:** the KAT tests in this crate; sealed backups already written (the seal's byte layout is a stored
  format, opened by `tools/seal-open`); signed price manifests already published, verified in the browser by
  `workers/api/public/store/verify.js`. Public wording about post-quantum is held to what is live by
  `tools/gates/pq-words.sh`. `kernel` names the module in 11 files ([consumers](../effects/consumers.md), row `pq`).
- **Does not hit:** sign-in, tokens or transport.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | seals backups, signs the price root, when configured |
| `ui-store` | verifies a signed root |

## See

- Source: [pq/mod.rs](../../../../crates/dowiz-core/src/pq/mod.rs)
