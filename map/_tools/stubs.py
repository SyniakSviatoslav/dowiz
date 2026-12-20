#!/usr/bin/env python3
"""Make a stub `AGENTS.md` for every module of `consumers.py` that has no map yet, so links to it resolve.

    python3 -I map/_tools/stubs.py

A stub is a title and one status line, `status: stub`; a module whose `AGENTS.md` exists is never touched.
Standard library only.
"""
import re
import sys
from pathlib import Path


def main():
    tools = Path(__file__).resolve().parent
    table = (tools / "consumers.py").read_text(encoding="utf-8")
    made = 0
    for name, universe in re.findall(r'^    \("([\w-]+)", "(live|leftover|ghost)",', table, re.M):
        entry = tools.parent / "modules" / name / "AGENTS.md"
        if entry.exists():
            continue
        entry.parent.mkdir(parents=True, exist_ok=True)
        entry.write_text(f"# {name}: module map\n\nstatus: stub ({universe}; not mapped yet; see [the inventory](../../inventory.md))\n",
                         encoding="utf-8", newline="\n")
        made += 1
    print(f"made {made} stubs")
    return 0


if __name__ == "__main__":
    sys.exit(main())
