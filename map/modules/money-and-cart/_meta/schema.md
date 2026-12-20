# Schema of this map

Two card types. File names are kebab-case.

## Object card (`objects/<cluster>/<name>.md`)

Frontmatter: `type: object`, `cluster:` (money, cart, fx, prices), `universe:` (live, leftover, ghost),
`status:` (verified, stale, stub), `verified:` (date and commit, required when verified), `entity:` (the owning
file), `description:` (one line; `_tools/index.py` prints it in `_index.md`).

Sections, in order: one sentence under the title, Why this shape, Shape (with `path:line`), Connected to,
If you change this (Hits / Does not hit, first order only), Surfaces, See.

## Process card (`processes/<name>.md`)

Frontmatter: `type: process`, `status:`, `verified:`, `consumes:` and `produces:` (lists of object card paths,
checked by `_tools/links.py`).

Sections: one sentence, Input, Movement, Output; Steps (numbered, each cited); If you change this; See.

## Rules

- Citations are `path:line` from the repository root, in backticks. `See` links are relative markdown links to the
  source file, so `links.py` proves the file exists.
- `universe` follows the evidence table in [../CONTEXT.md](../CONTEXT.md). A change of universe needs the grep
  that shows the caller, or its absence.
- `_index.md` files and [../effects/consumers.md](../effects/consumers.md) are generated. Edit the cards or the
  pattern table in `_tools/consumers.py`, then rerun the tool.
- No `_templates/` folder: a new card is a copy of the nearest card of the same type, with every section kept.
