# ui-lib effects: what would a change hit

One job: route a change in `workers/api/public/lib/` to the card or list to open. The importer lists are
generated: [consumers.md](consumers.md).

## I am changing...

| Change | Open | Hits |
|---|---|---|
| any script's exports | [consumers.md](consumers.md), the script's row | the apps listed; node tests beside the script (`*.test.mjs`) |
| what a script imports, or adding a script an app imports | this row | every importing app's service worker `SHELL` list; `tools/gates/sw-shell.sh` fails when a page's static import is missing from its shell, and an app with a missing shell file is blank offline |
| statuses, kinds, currencies | [vocab](../objects/vocab.md) | the kernel and the generator, not this file |
| the language set or a dictionary key | [language-set](../objects/language-set.md) | every dictionary; `crates/dowiz-hub/src/lang.rs`; `tools/gates/langs.sh` |
| money formatting or conversion | [browser-money](../../money-and-cart/objects/money/browser-money.md) | 19 importing files; the general map's copies table |
| socket messages | [live-socket](../objects/live-socket.md) | `workers/api/src/hubdo/socket.rs` |
| the console's stored queue or its merge | [replica](../objects/replica.md) | `workers/api/src/fold.rs`; `tools/gates/event-kinds.sh` |
| the offline queue | [outbox](../objects/outbox.md) | entries already queued on devices; `crates/dowiz-canvas/HOST-LIBS.md` |
| token reading or renewal | [session-renewal](../objects/session-renewal.md) | the Worker's `Claims` field names |
| a component or `ui.css` | [ui-components](../objects/ui-components.md) | 35 importing files; `tools/gates/ui-adoption.sh` |
| a `*-words.js` dictionary | [language-set](../objects/language-set.md) | every language must have every key |

## What points in from outside the tree

Installed service workers and open tabs run yesterday's copy of these scripts against today's Worker until they
update. Nothing else is known to import them from outside the tree.

## Check

`python3 -I map/_tools/consumers.py` regenerates the importer list; `python3 -I map/_tools/links.py` exits 0.
