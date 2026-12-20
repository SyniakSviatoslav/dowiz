---
type: object
cluster: ui-platform
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/learn/lessons.json
description: live - a lesson: a named tour over an app's real controls, written once in YAML and compiled into the manifest every app, the wiki and the recorder read
---

# Lesson

A lesson: a tour with a name, a role, a list it sits in and a place in a learner's progress.

## Why this shape

The YAML is the one source: the in-app tour loads the JSON compiled from it and the recorder reads the same YAML
for its actions and captions, so the tour card, the wiki and the video read one sentence
(`tools/learn/build-lessons.mjs:2-8`, `workers/api/public/lib/learn.js:11-14`). A lesson never acts: the tour
highlights and explains, the learner presses the control, and a step marked `writes` changes real data when they
do (`workers/api/public/lib/learn.js:25-27`).

## Shape

- source: `docs/learn/lessons/<role>/<id>.yaml`
- compiled: `workers/api/public/learn/lessons.json`, committed; at this commit 59 owner, 14 waiter, 8 courier and
  11 guest lessons in `sq`, `en`, `uk`, `ru` (the file's own `counts` and `langs`, first line)
- a lesson's fields, from its first record: `id`, `role`, `app`, `module`, `order`, `covers`, `writes`, `title`,
  `goal`, steps
- a step points at a TOUR ANCHOR in the app's markup: `data-tour="..."` in DOM apps, or the anchor a canvas scene
  node carries ([canvas-board](../../ui-room/objects/canvas-board.md))
- progress on the device: `dw_guide_<app>_<id>` and `dw_learn_<app>`
  (`workers/api/public/lib/learn.js:16-19`)
- videos: `workers/api/public/learn/media/manifest.json`; the files are served from R2 through
  `/api/learn/media` to a signed-in person (`workers/api/src/lib.rs:553`)

## Connected to

- **owned by:** `docs/learn/lessons/` (source), `tools/learn/build-lessons.mjs` (compiler)
- **read by:** `lib/learn.js` in the console, the room, the courier app and the storefront; `wiki/wiki.js`; the
  recorder under `tools/learn/`
- **joins:** [language-set](../../ui-lib/objects/language-set.md): every lesson carries every language

## If you change this

- **Hits:** `tools/gates/learn.sh` counts, against a ratcheted baseline: an anchor no lesson names, a step whose
  anchor left the app's source, a module of an app that no lesson covers, and a `lessons.json` that is invalid or
  stale against its YAML (`tools/gates/learn.sh:9-20`). So removing or renaming a `data-tour` anchor in ANY app,
  or adding a tab, tile, view or screen, reaches this gate. A changed lesson makes its recorded video stale (the
  gate warns).
- **Does not hit:** what any control does: a lesson holds no logic.

## Surfaces

| Surface | Role |
|---|---|
| `ui-admin`, `ui-room`, `ui-courier`, `ui-store` | carry anchors; run lessons |
| `ui-platform` | the wiki |
| `gates-deploy` | `learn.sh` |
| `docs` | the YAML source |

## See

- Source: [build-lessons.mjs](../../../../tools/learn/build-lessons.mjs), [learn.js](../../../../workers/api/public/lib/learn.js), [learn.sh](../../../../tools/gates/learn.sh)
