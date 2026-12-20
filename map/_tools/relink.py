#!/usr/bin/env python3
"""After a folder of cards was moved deeper, re-point the relative links that the move broke.

    python3 -I map/_tools/relink.py FOLDER

FOLDER is relative to the repository root. In every .md file under it, a markdown link whose target no longer
exists is tried again with one to four more `../` in front; the first form that exists replaces it. A link
that already resolves is left alone, and one that resolves under no form is printed and left alone. Run
`links.py` afterwards. Standard library only.
"""
import re
import sys
from pathlib import Path

LINK = re.compile(r"(\[[^\]]*\]\()([^)\s#]+)((?:#[^)\s]*)?\))")


def main():
    repo = Path(__file__).resolve().parent.parent.parent
    changed = unresolved = 0
    for md in sorted((repo / sys.argv[1]).rglob("*.md")):
        text = md.read_text(encoding="utf-8")

        def fix(m):
            nonlocal changed, unresolved
            target = m.group(2)
            if "://" in target or target.startswith(("mailto:", "/")) or (md.parent / target).exists():
                return m.group(0)
            for extra in range(1, 5):
                if (md.parent / ("../" * extra + target)).exists():
                    changed += 1
                    return m.group(1) + "../" * extra + target + m.group(3)
            unresolved += 1
            print(f"unresolved: {md.relative_to(repo)}: {target}")
            return m.group(0)

        new = LINK.sub(fix, text)
        if new != text:
            md.write_text(new, encoding="utf-8", newline="\n")
    print(f"relinked {changed} links, {unresolved} unresolved")
    return 1 if unresolved else 0


if __name__ == "__main__":
    sys.exit(main())
