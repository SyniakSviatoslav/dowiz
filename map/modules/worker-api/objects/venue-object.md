---
type: object
cluster: venue-object
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/src/hubdo.rs
description: live - `HubImages`, the Durable Object that holds one venue's images in memory and is their single writer
---

# Venue object

`HubImages`: one Durable Object per venue, holding that venue's images; in product words, "the venue's hub".

## Why this shape

The image has a home that outlives a request: reads are a field access, one instance is the single writer, and
`id_from_name(location_id)` gives each venue its own storage (`workers/api/src/hubdo.rs:1-24`). No SQL reaches it;
storage is a key and value map. Images are chunked at 96 KiB under the platform's 128 KiB value limit, and the meta
record is written last, so a crash leaves the previous generation readable (`workers/api/src/hubdo.rs:30-33`).

## Shape

- `pub struct HubImages`: `workers/api/src/hubdo.rs:130`; `fetch` and `alarm`: `workers/api/src/hubdo.rs:265`, `:297`
- its own router, for `/fold/<what>` requests: `workers/api/src/hubdo/route.rs:15`
- `/fold/command`: a whole request run inside the object (`workers/api/src/hubdo/route.rs:89`), see
  [run-in-venue-object](../processes/run-in-venue-object.md)
- `Kind`, the closed set of requests it can run whole, and `Command`, the carried request:
  `workers/api/src/hubdo/command.rs:47`, `:157`
- `OrderView`, the projection of one order, re-exported from `dowiz_hub::room::view`:
  `workers/api/src/hubdo.rs:127`
- `Fix`, a courier's last position, in memory only: `workers/api/src/hubdo.rs:119`
- the binding name is `HUB` (`workers/api/src/lib.rs:176`); a platform-wide object of the same class holds
  identity, sessions and the registry (`workers/api/src/hubdo/command.rs:36`)

## Connected to

- **owns:** the venue's stored images: the order log, catalogue, settings, stock, tables and logs, in the formats of
  [dowiz-hub](../../dowiz-hub/AGENTS.md)
- **owned by:** the `venue-object` cluster
- **joins:** [place](place.md), which names which object to ask; `hubstore`, the Worker-side functions that ask it

## If you change this

- **Hits:** storage keys and chunking are a stored format for every venue; a change needs a path for images
  already written. 280 files outside the cluster name it ([clusters](../effects/clusters.md), `venue-object`).
  A new `Kind` needs its handler row in `workers/api/src/hubdo/command/relayed.rs` and its route line. The object
  class is declared to the platform with its migration (`workers/api/wrangler.toml:178-187`).
- **Does not hit:** the image formats themselves: those are `dowiz-hub`'s, and the object only loads and saves
  bytes.

## Surfaces

| Surface | Role |
|---|---|
| every Worker cluster | reaches a venue's data only through it |
| `ui-admin`, `ui-room`, `ui-courier`, `ui-store` | hold a socket for live changes through `workers/api/public/lib/live.js` (`workers/api/src/live.rs`) |

## See

- Source: [hubdo.rs](../../../../workers/api/src/hubdo.rs)
