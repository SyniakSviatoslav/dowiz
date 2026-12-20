# kernel: module map

One module map of the [general map](../../AGENTS.md). `kernel/` is the crate `dowiz-kernel`: a FACADE that
re-exports `dowiz-core` and adds std-side modules of its own. Universe: live, because the Worker links it with
the feature `json-api` (`workers/api/Cargo.toml:29`); but the Worker takes eight module names through it and
nothing else. Read at commit `27694a89` on 2026-12-20: 321 tracked files, 1,219 lines in `kernel/src/lib.rs`.

## Where things live

| File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | what the facade is made of; what the deployed code takes from it; what else is in the folder |
| [objects/facade.md](objects/facade.md) | the one card: the eight names the Worker imports, and what a change to them hits |
| [effects/CONTEXT.md](effects/CONTEXT.md) | "I am changing X under `kernel/`": what it hits |

## Route by task

| If you are | Go to | Then stop at |
|---|---|---|
| looking for the code of `dowiz_kernel::<something>` | [facade](objects/facade.md) | the card: the code is almost always in `crates/dowiz-core` |
| changing orders, money, bookings, threads, estimates | [dowiz-core](../dowiz-core/AGENTS.md) | that module map |
| changing a module that exists only under `kernel/src` | [CONTEXT.md](CONTEXT.md), "The facade's own modules" | the dependants table |
| changing `kernel/Cargo.toml` features | [effects/CONTEXT.md](effects/CONTEXT.md) | its feature row |
