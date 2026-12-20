# bebop-lang: what it is and why it is leftover

## Why leftover

- The deployed Worker is Rust compiled to wasm, with JavaScript assets (`workers/api/wrangler.toml`,
  `workers/api/Cargo.toml:29-36`). No `.bp` file is compiled into either.
- The language targets AArch64 only (`bebop-lang/README.md`, first paragraph); the Worker runs wasm.

"Leftover" is a statement about the deployed product, not about activity: the folder was last changed
2026-11-02 and has its own roadmap.

## Nouns by folder

| Folder | Files | What |
|---|---|---|
| `bebop-lang/bench/` | 1,014 | benches, oracles and goldens, including comparisons against Rust |
| `bebop-lang/selfhost/` | 191 | the compiler and standard library written in the language itself |
| `bebop-lang/docs/` | 111 | the language reference, traps, the token-economy notes |
| `bebop-lang/tools/` | 88 | Python and shell tools: architecture checks, graph extraction, the compute slot |
| `bebop-lang/formal/` | 36 | Lean proofs |
| `bebop-lang/samples/`, `compiler/`, `seed/` | 15, 13, 3 | samples; compiler pieces; the assembly loader |

By its README: a loader runs `bebop.bin`, which compiles `.bp` source to machine words and is itself compiled
from `bebop.bp` to a byte-exact fixpoint. Counts are from `git ls-files`; nothing under it was read beyond the
README's head.

## What the product's tooling calls

| Part | Called by | For |
|---|---|---|
| `bebop-lang/tools/slot.sh` | `tools/deploy/deploy.sh:42`; named as the way to run heavy gates (`tools/gates/run-all.sh:8`) | one compute slot on the box, so heavy steps do not run side by side |
| `bebop-lang/formal/` | `tools/gates/lean.sh:2`, and CI's `lean` job | the Lean gate checks these proofs |
| `bebop-lang/seed/` and `bebop.bin` with `selfhost/std/` | `crates/dowiz-hub-wasm/gate.sh:74-75` | one of the reader gate's readers of an einfile image is written in the language ([image-format](../einfile/objects/image-format.md)) |

So removing or moving `bebop-lang/` breaks the deploy script's default slot, the Lean gate and one reader of the
reader gate. 18 files of `gates-deploy` name the folder ([modules](../../effects/modules.md), section
`bebop-lang`).

## Names that mislead

| Name | Here | Also |
|---|---|---|
| "bebop" | this language | `bebop2/` at the repo root (one Markdown file) and the external protocol the [mesh-adapter](../mesh-adapter/AGENTS.md) points at |
| `bebop-lang/AGENTS.md` | the language project's own rules | the repo root's `AGENTS.md`; this map's `AGENTS.md` files |
| `graphify-out/` | generated and ignored, absent from a checkout | the root `CLAUDE.md` explains it |
