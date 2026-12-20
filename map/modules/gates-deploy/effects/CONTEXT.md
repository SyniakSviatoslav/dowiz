# gates-deploy effects: which gate reads what you are changing

One job: from a kind of change to the gate that will read it. Each gate's own header is the rule; the rows below
were written from those headers ([gates.md](gates.md) holds every gate's first line), not from running the
gates.

## I am changing...

| Change | Gate under `tools/gates/` | What it refuses |
|---|---|---|
| a route in `workers/api/src/lib.rs` | `ui-reach.sh` | a route no screen calls and no exemption names |
| a route a phone can replay | `idempotent.sh`, `idem-done.sh` | a replayable route that is not idempotent on the server; an exit after the write that does not mark it done |
| a request body's struct, or a browser sender's keys | `body-fields.mjs`, `strict-body.sh` | a key the struct does not declare; a handler parsing with `req.json()` |
| who may act on an object | `principal-binds.sh`, `one-venue.sh` | a principal not bound to the object it acts on; a request that reads two venues |
| an event kind, a status word | `event-kinds.sh`, `vocab.sh`, `vocabulary.sh` | the Rust and browser sets differing; a hand-edited generated vocabulary; a client word the kernel does not have |
| money arithmetic | `float-money.sh` | a float in money code, counted against a baseline |
| a clock read | `clock.sh`, `venue-clock.sh` | the Worker deciding the time in a second place; a venue's day read from the wrong zone or instant |
| a stored format | `migration-law.sh`, `scheme-armed.sh`, `one-image.sh`, `conformance.sh`, `reader-repro.sh`, `verify-file.sh`, `ffi-readers.sh` | a format change without its migration law; a log not armed with the venue's id scheme; two images in one transaction; a reader that disagrees with the fixtures |
| what crosses the Worker to object hop | `dataflow.sh` | a whole source image carried across the hop |
| a person's data, a consent, a customer card field | `personal-data.sh`, `consent.sh`, `record.sh`, `no-tracking.sh`, `no-scoring.sh` | a place holding a person with no row; an un-consented send; a card field a fold already knows; guest behaviour leaving the device; a participant being scored |
| where an order came from | `channel-closed.sh` | a channel outside the closed set |
| a browser script's imports | `sw-shell.sh` | a service worker shell that does not list a module its page imports |
| markup, controls, icons | `tap-size.sh`, `ui-adoption.sh`, `icons.mjs` | a control too small for a thumb; hand-rolled UI a `lib/ui` component replaces; an icon name not in `lib/icons.css` |
| words, languages | `langs.sh`, `pq-words.sh` | a dictionary missing a language; public words about post-quantum that say more than is live |
| a lesson, a tour anchor, a new screen | `learn.sh` | see [lesson](../../ui-platform/objects/lesson.md) |
| the canvas crate or its host files | `canvas-wire.sh`, `canvas-frame.sh`, `canvas-ctxloss.sh`, `canvas-dom.sh` | see [canvas-board](../../ui-room/objects/canvas-board.md) |
| a large file | `file-size.sh` | a file crossing the line cap, or the largest file growing |
| SQL anywhere | `no-sql.sh` | any |
| a dependency | `deps-audit.sh` | a known high or critical advisory in a shipped lockfile |
| a workflow file | `ci-refs.sh` | a workflow that does not parse, a `run:` step naming a missing file, a secret not named in `docs/operations.md` |
| a path cited in root `CLAUDE.md`, `AGENTS.md`, `DECISIONS.md`, `CONTEXT-INDEX.md` | `paths.sh` | a backticked path that does not exist (`tools/gates/paths.sh:36`); it does not read `map/` |
| a link between two systems | `integration-matrix.sh` | a link with no status, or "tested" with no proof |
| any `*.test.mjs` under `workers/api/public` | the `browser-units` row | a failing unit |
| `tools/evals/` or `workers/watch/test/` | the `evals-harness` row | a failing harness test |
| a gate, a proof, a baseline | [gate](../objects/gate.md) | CI and every deploy |
| `tools/deploy/` | [deploy](../objects/deploy.md) | every later release |

## What points in from outside the tree

GitHub's schedule and secrets for the workflows; the Cloudflare account the deploy uploads to; the QA venue the
live gates drive; the box's compute slot script under `bebop-lang/tools/` that the deploy calls.

## Check

`python3 -I map/_tools/links.py` exits 0. `python3 -I map/_tools/gates.py` regenerates [gates.md](gates.md).
