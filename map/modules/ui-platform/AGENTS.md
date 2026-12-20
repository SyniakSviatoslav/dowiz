# ui-platform: module map

One module map of the [general map](../../AGENTS.md). What the platform's own host serves and the lessons every
app shows: `workers/api/public/platform/` (the front door and the main hub), `workers/api/public/wiki/` (the
lesson library) and `workers/api/public/learn/` (the lesson manifest). Universe: live, static assets of the
Worker. Read at commit `27694a89` on 2026-12-20: 21 files under `platform/`, 5 under `wiki/`, 3 under `learn/`.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | the three folders, the host rule that picks the front door, the routes called |
| [objects/](objects/_index.md) | card: the lesson |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X here": what it hits |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| changing a lesson, a tour anchor, or adding a screen to any app | [lesson](objects/lesson.md) | the gate the card names |
| changing what the bare domain shows | [CONTEXT.md](CONTEXT.md), the host rule | `workers/api/src/lib.rs:246-276` |
| changing how a venue's hub is created | [place](../worker-api/objects/place.md) | the platform routes |
