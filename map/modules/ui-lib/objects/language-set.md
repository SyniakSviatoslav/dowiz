---
type: object
cluster: ui-lib
universe: live
status: verified
verified: 2026-12-20 @ 27694a89
entity: workers/api/public/lib/langs.js
description: live - `langs.js`, the four UI languages, once for the browser, with a Rust twin in dowiz-hub
---

# Language set

`LANGS`: the languages the product speaks, `sq`, `en`, `uk`, `ru`, in switcher order.

## Why this shape

Every surface imports its languages from one file, and a gate refuses a list of language codes anywhere else and
a dictionary that lacks a key in any language (`workers/api/public/lib/langs.js:3-7`). The file has no imports and
no DOM, so node and the browser load the same module (`workers/api/public/lib/langs.js:9-10`).

## Shape

- `LANGS`, `NAMES`, `INTL`: `workers/api/public/lib/langs.js:14`, `:17`, `:21`
- `MEDIA_LANGS` (all but `ru`), `SLAVIC`: `workers/api/public/lib/langs.js:25`, `:28`
- `isLang`, `norm`, `tagFor`, `pickLang`, `pluralIndex`, `scriptLang`, `pick`:
  `workers/api/public/lib/langs.js:30`, `:33`, `:39`, `:44`, `:52`, `:69`, `:79`
- the Rust twin: `pub const LANGS: [&str; 4]` in `crates/dowiz-hub/src/lang.rs:11`, with `is_lang`,
  `is_media_lang`, `norm`

## Connected to

- **joins:** each app's dictionary (`admin/i18n.js`, `store/i18n.js` and the `*-words.js` files of this module)
- **a twin of:** `crates/dowiz-hub/src/lang.rs`; the pair is guarded, since the gate reads the Rust file too
  (`tools/gates/langs.mjs:35`), so it is among the guarded pairs of the general map's
  [effects](../../../effects/CONTEXT.md), not in its hand-kept table

## If you change this

- **Hits:** adding a language is one edit here, one in `lang.rs`, and the words in every dictionary
  (`workers/api/public/lib/langs.js:7`); `tools/gates/langs.sh` (rules in `tools/gates/langs.mjs`) fails until
  every dictionary has every key. 34 files outside the module import it, 6 of them under `tools/`
  ([consumers](../effects/consumers.md), row `lib/langs.js`). The Worker validates a language through the Rust
  twin; 22 Worker files name `dowiz_hub::lang`.
- **Does not hit:** stored content in a language that was removed: nothing here migrates it.

## Surfaces

| Surface | Role |
|---|---|
| every `ui-*` module | imports it |
| `worker-api` | uses the Rust twin |

## See

- Source: [langs.js](../../../../workers/api/public/lib/langs.js), [lang.rs](../../../../crates/dowiz-hub/src/lang.rs)
