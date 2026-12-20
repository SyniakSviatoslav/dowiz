---
type: object
cluster: ui-room
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: crates/dowiz-canvas/src/lib.rs
description: live - the kitchen board: a zero-DOM scene engine in a committed wasm, replayed on one canvas by a small loader
---

# Canvas board

The canvas board: the room and kitchen board drawn by Rust on one `<canvas>`, with no DOM elements for its parts.

## Why this shape

Each frame Rust builds a SCENE (every tappable thing with an id, a tour anchor and an integer rectangle, so
hit-testing and the lessons need no DOM element) and a COMMAND BUFFER of rects and text runs with a hash over its
content, so two frames can be compared byte for byte (`crates/dowiz-canvas/src/lib.rs:4-11`). Text is rasterised
by the browser's Canvas2D; layout is integer CSS pixels and the loader multiplies by the device pixel ratio once
(`crates/dowiz-canvas/src/lib.rs:12-14`). No allocator: pools are fixed, and what does not fit is counted and
drawn as a line saying so (`crates/dowiz-canvas/src/lib.rs:19-20`).

## Shape

- the crate: `scene.rs`, `cmd.rs`, `text.rs`, `layout.rs`, `lang.rs` under `crates/dowiz-canvas/src/`
- strings: an exhaustive match per word with all four languages, so a missing language is a compile error
  (`crates/dowiz-canvas/src/lib.rs:16-17`)
- built by `crates/dowiz-canvas/build.sh:38`, promoted to `workers/api/public/room/canvas/board.wasm` with
  `board.wasm.src` (`crates/dowiz-canvas/build.sh:42-43`)
- the host: `canvas/loader.js` (`start(canvas, wasmUrl, { langs, dark, restoring, onIntent, onInput })`,
  `workers/api/public/room/canvas/loader.js:7`), `canvas/board.js` (the adapter: routes and intents,
  `workers/api/public/room/canvas/board.js:1-8`)
- the host files' long comments live in the crate's `lib.rs`, because every shipped byte counts against the wire
  budget (`crates/dowiz-canvas/src/lib.rs:22-23`)

## Connected to

- **joins:** [kitchen-tablet](kitchen-tablet.md), whose sync the board triggers; the staff routes it reads
  (`/api/staff/kitchen`, `/api/staff/stock/decisions`)
- **a second copy of:** the product's words: this crate's `lang.rs` holds its own strings, apart from the apps'
  dictionaries; whether `tools/gates/langs.sh` covers it was not checked

## If you change this

- **Hits:** the committed `board.wasm`: `tools/gates/canvas-wire.sh` fails when `board.wasm.src` is not the digest
  of the crate's sources, and holds the surface to a wire budget (`tools/gates/canvas-wire.sh:8`, `:21`). Three
  more gates measure the running surface: `tools/gates/canvas-frame.sh`, `tools/gates/canvas-ctxloss.sh`,
  `tools/gates/canvas-dom.sh` (thresholds in `tools/gates/canvas.mjs`). The lessons point at tour anchors the
  scene carries.
- **Does not hit:** the DOM room app, which shares no code with the board except `lib/` modules the host imports.

## Surfaces

| Surface | Role |
|---|---|
| `ui-room` | the kitchen's screen |
| `gates-deploy` | four canvas gates |

## See

- Source: [lib.rs](../../../../crates/dowiz-canvas/src/lib.rs), [board.js](../../../../workers/api/public/room/canvas/board.js)
