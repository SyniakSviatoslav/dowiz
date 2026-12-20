# ui-platform effects: what would a change hit

One job: route a change in the front door, the main hub, the wiki or the lessons to what it reaches.

## I am changing...

| Change | Open | Hits |
|---|---|---|
| a lesson's YAML, or a tour anchor in any app | [lesson](../objects/lesson.md) | rebuild `lessons.json`; `tools/gates/learn.sh`; the recorded video goes stale |
| a tab, tile, view or screen in any app | [lesson](../objects/lesson.md) | the gate counts a module no lesson covers |
| which page the root serves | [CONTEXT.md](../CONTEXT.md), the host rule | every venue's storefront root and the bare domain |
| the front door's words | [language-set](../../ui-lib/objects/language-set.md) | `landing-words.js`; public claims about cryptography are checked by `tools/gates/pq-words.sh` |
| creating a venue's hub | [place](../../worker-api/objects/place.md) | `/api/platform/hubs`; `workers/api/src/platform.rs` |
| the waitlist form | this row | `/api/waitlist`, and the hub's list at `/api/platform/waitlist` |
| the wiki | this row | `wiki-core.js` is pure and tested by `wiki.test.mjs`; media needs a signed-in session |

## What points in from outside the tree

Search engines and links to the bare domain; whatever DNS and Worker routes map hosts to this Worker (not in the
tree beyond `workers/api/wrangler.toml`); lesson videos stored in R2.

## Check

`python3 -I map/_tools/links.py` exits 0.
