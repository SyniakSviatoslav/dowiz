# ui-platform: how to walk it

One job: name the three folders and what decides who sees them. Paths are under `workers/api/public/`.

## The host rule

The Worker takes back only `/`. On the platform's own host (`PLATFORM_HOST`, default `dowiz.org`, and its `www.`)
the root is `platform/index.html`; on any other host it is `store/index.html`, the venue's storefront
(`workers/api/src/lib.rs:246-276`). Neither document may be `/index.html`: the asset layer normalises that to `/`
and the Worker would fetch itself (`workers/api/src/lib.rs:260-267`).

## The folders

| Folder | Files | What |
|---|---|---|
| `platform/` | `index.html`, `landing.js`, `landing-words.js`, three stylesheets, images and three videos | the front door: motion and its languages; links to the hub (`workers/api/public/platform/index.html:45`); a waitlist form posting to `/api/waitlist` |
| `platform/` | `hub.html`, `app.js` | the main hub: an administrator signs in, sees the hubs, makes one; everything a venue does afterwards is on the venue's host (`workers/api/public/platform/app.js:1-5`). The token is kept in memory only (`workers/api/public/platform/app.js:12-17`) |
| `wiki/` | `index.html`, `wiki.js`, `wiki-core.js` | the lesson library: every lesson of every track with its video; filled from `learn/lessons.json`; media through `/api/learn/media` |
| `learn/` | `lessons.json`, `media/manifest.json` | the compiled lessons and the recorded videos' manifest; see [lesson](objects/lesson.md) |

## Routes the hub calls

`/api/auth/login`, `/api/auth/refresh`, `/api/platform/hubs` (read and create), `/api/platform/waitlist`,
`/api/platform/errors` (`workers/api/public/platform/app.js:49`, `:76`, `:108`, `:134`, `:158`, `:192`). The
Worker's platform routes are registered at `workers/api/src/lib.rs:387-393`.

## Outside code

The front door imports vendored animation libraries from `lib/vendor/` (gsap, SplitText, ScrollTrigger, lenis).
Their licences were not checked in this audit.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| "hub" | `hub.html`, the platform administrator's screen | `dowiz-hub`, the crate; "a venue's hub", the venue object and its console |
| `app.js` | the main hub's script | every app's entry has this name |
| `learn/` | data only: the manifest | `lib/learn.js`, the module that runs a lesson; `tools/learn/`, the builder and recorder; `docs/learn/`, the source |
| `platform` | this folder and the bare domain | `workers/api/src/platform.rs`, the server side; `tools/platform/` |

## Check

`python3 -I map/_tools/links.py` exits 0.
