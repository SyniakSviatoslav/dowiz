---
type: process
status: verified
verified: 2026-12-20 @ 27694a89
consumes: [../objects/route-table.md, ../objects/place.md, ../objects/route-seam.md]
produces: [../objects/venue-object.md]
---

# run-in-venue-object

A request whose route is written `routed(Kind::X)` is carried whole to the venue's Durable Object and its handler
runs there.

## Input, movement, output

Input: the request as the Worker received it. Movement: the Worker picks the venue, packs the request into a
`Command`, sends ONE request to that venue's object; the object rebuilds the request and runs the route's handler
in its own turn. Output: the object's answer, piped back to the client unread.

## Why this shape

A handler that loads several images from the Worker pays one object round trip per image; run inside the object,
the images are in memory and the request is one turn of the single writer. The handler file keeps its name and
body (`workers/api/src/lib.rs:325-326`).

## Steps

1. The route line names a kind: `routed(Kind::X)`, or `routed_slug(Kind::X)` for a public `/:slug/` route
   (`workers/api/src/hubdo/command/relayed.rs:34`, `:40`).
2. `forward` finds the venue with `Place::of_any` (the token's claim, else the Host); `routed_slug` uses
   `Place::of_slug` (`workers/api/src/hubdo/command.rs:177`, `workers/api/src/hubdo/command/relayed.rs:46`).
3. `send_to` reads the body as text and builds a `Command`: kind, venue, the path parameters that kind declares,
   method, the request's clock `now_ms`, URL, headers, body (`workers/api/src/hubdo/command.rs:188-203`).
4. It posts the command to `https://hub/fold/command` on the venue's stub and relays the answer without copying
   its body into the Worker (`workers/api/src/hubdo/command.rs:204-211`).
5. In the object, `command_route` parses the command, refuses it with 409 if this object is not that venue or the
   kind belongs to the platform object, rebuilds the `Call`, and builds a `Ctx` with the carried clock and
   parameters (`workers/api/src/hubdo/command.rs:232-247`).
6. The kind is matched to its handler: catalogue edits first (`workers/api/src/hubdo/command.rs:253`), then the
   table in `in_object` (`workers/api/src/hubdo/command/relayed.rs:69`).
7. The handler runs as it would in the Worker; when it asks for its own venue's object, it is answered by this
   object directly (`workers/api/src/hubdo/timer.rs:235`).

## If you change this

- A new routed kind needs four things in step: the `Kind` arm, its parameter list (`Kind::params` or
  `relayed::params`), its handler arm, and the route line. A missing parameter name means the handler reads no
  such parameter inside the object.
- `Command` is serialised between the Worker and the object of the same deploy; a field change does not need a
  stored-data migration, but both halves ship together.
- The clock is carried, not re-read: a handler inside the object sees the Worker's `now_ms`.

## See

- [venue-object](../objects/venue-object.md), [place](../objects/place.md), [route-table](../objects/route-table.md)
