# ui-lib: how to walk it

One job: name every shared browser script once, and say which ones repeat a rule that also lives in Rust. Paths
are under `workers/api/public/lib/`. An app imports a script by its served path, `/lib/<file>`; node tests load the
same file by a relative path. "Apps" is from [effects/consumers.md](effects/consumers.md).

## Scripts

| Group | Scripts | What | Twin on the server |
|---|---|---|---|
| vocabulary | `vocab.js` | order statuses, next steps, fulfilment kinds, currencies and decimals | generated from the kernel by `tools/gen-vocab`; see [vocab](objects/vocab.md) |
| languages | `langs.js` | the four UI languages, tags, plural index | `crates/dowiz-hub/src/lang.rs:11`; see [language-set](objects/language-set.md) |
| money | `money.js`, `paid-with.js` | format, convert, display rates; how an order was paid | see [browser-money](../money-and-cart/objects/money/browser-money.md) |
| live data | `live.js`, `replica.js`, `retry.js`, `body.js` | one socket with a poll fallback; the console's stored copy of the queue; a refused read asked again; a response body as an object | the hub's socket (`workers/api/src/live.rs`); `EventKind` numbers in `replica.js` |
| writes | `outbox.js`, `outcome-logic.js`, `outcome-words.js`, `draft.js`, `draft-logic.js`, `draft-words.js` | the offline write queue; one notice per write; what a person typed, kept across a reload | idempotency keys (`workers/api/src/idempotency/`) |
| session | `session-logic.js` | renewing a token before it ends | token claims (`workers/api/src/auth.rs:102`) |
| orders | `fulfilment.js`, `stamps.js` | how an order reaches the person; the stamp card's two rules | `crates/dowiz-core/src/fulfilment.rs`; the loyalty service |
| booking | `booking-time.js`, `booking-guest.js`, `floorplan.js` | a booking's slot in the venue's day; a guest's rules; the floor editor's rules | `workers/api/src/booking/` |
| menu | `blocks.js`, `dish-edit.js`, `sense-words.js`, `shrink.js`, `ar.js` | the published menu kept on the device; the dish sheet's saved values; taste words; photo re-encode; a dish at real size | `crates/dowiz-hub/src/sense.rs` |
| help | `guide.js`, `learn.js`, `mcp.js`, `mcp-words.js`, `voice.js` | the first-run tour, lessons, the MCP panel, speech in | lessons compiled by `tools/learn` |
| push | `push.js`, `push-sw.js`, `push-words.js` | the opt-in control and the service workers' half | `workers/api/src/notify.rs` |
| ambience | `dust.js`, `tide-sea.js`, `particle-cloud.js` | canvas and WebGL backgrounds | none |
| components | `ui/index.js` and `ui/*.js`, `ui/ui.css` | buttons, fields, sheets, toasts, badges, lists; see [ui-components](objects/ui-components.md) | none |

`push-words.js` shows 0 outside the module because only `push.js` imports it, by a relative path
(`workers/api/public/lib/push.js:17`).

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `money.js` | `lib/money.js`, formatting and conversion | `lib/ui/money.js`, the `amount` and `stat` components |
| `body.js` | a RESPONSE body read safely | `workers/api/src/body.rs`, a REQUEST body parsed strictly |
| `vocab.js` | generated kernel facts | `tools/gates/vocabulary.sh`, which checks words and colours per status |
| `learn.js` | the lessons player | `workers/api/src/learn.rs`, the route; `workers/api/public/platform/learn/`, the pages |
| `STATUSES` | the order statuses (`workers/api/public/lib/vocab.js:36`) | `ui/badge.js` also exports a `STATUSES` (`workers/api/public/lib/ui/index.js:13`) |

## Check

`python3 -I map/_tools/consumers.py` regenerates the consumer list; `python3 -I map/_tools/links.py` exits 0.
