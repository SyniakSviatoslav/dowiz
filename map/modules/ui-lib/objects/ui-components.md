---
type: object
cluster: ui-lib
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/lib/ui/index.js
description: live - `lib/ui/`, the shared components: pure render functions returning escaped HTML, and small binders
---

# UI components

`lib/ui/`: the one import an app needs for buttons, fields, sheets, toasts, badges and lists.

## Why this shape

Every export is either a pure render function (options in, escaped HTML string out) or a binder that takes an
element, so components are tested in node without a browser (`workers/api/public/lib/ui/index.js:1-10`). An app
gives it its translator once with `useTranslator`.

## Shape

- the entry and its exports: `workers/api/public/lib/ui/index.js:11-25`
- core: `esc`, `cx`, `attrs`, `icon`, `label`, `text`, `useTranslator`, `tr`, `uid`, `TONES`, `orderRef`,
  `codeWord` (`workers/api/public/lib/ui/index.js:11`)
- components: `button`, `iconButton`, `badge`, `status`, `chip`, `field`, `inputRow`, `alert`, `segmented`,
  `tabs`, `row`, `list`, `emptyState`, `skeleton`, `toastHost`, `createToaster`, `sheet`, `openSheet`,
  `confirmSheet`, `amount`, `stat`, `card`, `section`, `para`, `when`, `mmss`
- the stylesheet: `workers/api/public/lib/ui/ui.css`
- the written API: `docs/design/DESIGN-SYSTEM.md`; every component in every state: `workers/api/public/ui-gallery/`

## Connected to

- **joins:** each app's dictionary through the translator; `lib/vocab.js` for statuses in `badge.js`
- **looks like but is not:** `lib/money.js`; `ui/money.js` only renders an amount

## If you change this

- **Hits:** 35 files outside the module import the entry: `ui-admin` 23, `ui-courier` 4, `ui-room` 4, `ui-store`
  3, `ui-kit` 1 ([consumers](../effects/consumers.md), row `lib/ui/index.js`). A changed class name hits
  `ui.css` and any app stylesheet that styles a `ui-` class. A new file in `ui/` that `index.js` imports must be
  in every importing app's service worker shell (`tools/gates/sw-shell.sh`). `tools/gates/ui-adoption.sh` counts
  hand-rolled controls per app, and the count may only fall.
- **Does not hit:** `ui-platform`'s pages, which do not import the entry by path.

## Surfaces

| Surface | Role |
|---|---|
| `ui-admin`, `ui-courier`, `ui-room`, `ui-store`, `ui-kit` | import it |

## See

- Source: [index.js](../../../../workers/api/public/lib/ui/index.js)
- API: [DESIGN-SYSTEM.md](../../../../docs/design/DESIGN-SYSTEM.md)
