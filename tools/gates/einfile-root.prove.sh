#!/bin/sh
# einfile-root's proof: the checkout it prints is the pin's, and anything else is a refusal.
#   1. this tree                                  -> rc 0, a directory whose git HEAD is the pin's rev
#   2. a pin naming a rev no checkout holds       -> rc 1, "no einfile checkout at"
#   3. a pin with no rev                          -> rc 1, "names no rev"
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$HERE/../.." && pwd)
SCRATCH=$(mktemp -d)
trap 'rm -rf "$SCRATCH"' EXIT
fail=0
REV=$(sed -n 's/^rev *= *//p' "$REPO/einfile.pin")
want() { # want <rc> <label> <text> <root>
  sh "$HERE/einfile-root.inc" "$4" > "$SCRATCH/out" 2>&1; rc=$?
  echo "prove: $2 -> rc=$rc (want $1): $(head -1 "$SCRATCH/out")"
  [ "$rc" -eq "$1" ] && grep -qF -- "$3" "$SCRATCH/out" || { cat "$SCRATCH/out"; fail=1; }
}
want 0 "this tree" "/" "$REPO"
d=$(sh "$HERE/einfile-root.inc" "$REPO" 2>/dev/null)
[ -n "$d" ] && [ "$(git -C "$d" rev-parse HEAD 2>/dev/null)" = "$REV" ] && echo "prove: printed root's HEAD is the pin" \
  || { echo "prove: printed root '$d' is not a checkout of $REV"; fail=1; }
mkdir -p "$SCRATCH/r"; ln -s "$REPO/crates" "$SCRATCH/r/crates"
sed 's/^rev = .*/rev = 0000000000000000000000000000000000000000/' "$REPO/einfile.pin" > "$SCRATCH/r/einfile.pin"
want 1 "a rev no checkout holds" "no einfile checkout at" "$SCRATCH/r"
sed '/^rev = /d' "$REPO/einfile.pin" > "$SCRATCH/r/einfile.pin"
want 1 "a pin with no rev" "names no rev" "$SCRATCH/r"
[ "$fail" -eq 0 ] && echo "einfile-root.prove: GREEN -- 4 of 4 checks" || echo "einfile-root.prove: RED"
exit "$fail"
