---
type: object
cluster: dowiz-hub
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-hub/src/logimage.rs
description: live - `LogImage`, an append-only chained log for records that are not orders
---

# Log image

`LogImage`: an append-only image of short records, each with a kind, a subject and a JSON body.

## Why this shape

It is the order log's design generalised, and inherits its fixes: record and tip are one commit, a full image
doubles instead of refusing, the copy goes oldest first, ids are chained (`crates/dowiz-hub/src/logimage.rs:15-29`).

## Shape

- `pub struct Entry`, `pub struct LogImage`: `crates/dowiz-hub/src/logimage.rs:58`, `:68`
- payload: `[kind_len][kind][subject_len][subject][json]` behind a 16-byte nonce
  (`crates/dowiz-hub/src/logimage.rs:31-35`)
- `create`, `create_sized`, `load`, `to_bytes`, `len`, `usage` (`crates/dowiz-hub/src/logimage.rs:118`, `:122`,
  `:129`, `:133`, `:137`, `:145`)
- `append(kind, subject, json)`, `newest`, `entries`, `quarantined`, `chain_check`, `keep(n)`
  (`crates/dowiz-hub/src/logimage.rs:167`, `:190`, `:197`, `:210`, `:224`, `:238`)
- `set_entropy`, `set_sha256`, `writes_sha256` (`crates/dowiz-hub/src/logimage.rs:151`, `:157`, `:162`)
- born at `DEFAULT_LOG_BYTES`, 64 KiB (`crates/dowiz-hub/src/logimage.rs:43`)

## Connected to

- **joins:** `einstore::evlog` (`crates/dowiz-hub/src/logimage.rs:39`)
- **looks like but is not:** [order-log](order-log.md): same chain, different payload and reader

## If you change this

- **Hits:** every log the Worker keeps in this shape; 36 files of `worker-api` name `dowiz_hub::logimage`
  ([consumers](../effects/consumers.md), row `logimage`). The Worker arms each one with the venue's id scheme
  before appending; a gate checks that (`tools/gates/scheme-armed.sh`).
- **Does not hit:** `StockLog` (`crates/dowiz-hub/src/stock.rs:141`), which is its own log type.

## Surfaces

| Surface | Role |
|---|---|
| `worker-api` | the only caller outside the crate; 5 non-test files call `LogImage::load` |

## See

- Source: [logimage.rs](../../../../crates/dowiz-hub/src/logimage.rs)
