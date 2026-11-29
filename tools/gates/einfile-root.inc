#!/bin/sh
# EINFILE-ROOT: print the directory of the einfile checkout at the pin, for the gates that run einfile's own
# tools (the C ABI reader, the one-file verifiers, examples/read.mjs) beside dowiz's.
#   sh tools/gates/einfile-root.inc [ROOT]    (ROOT = this repo by default; `.inc`: a helper, not a gate of run-all)
# The checkout is cargo's own (`$CARGO_HOME/git/checkouts/einfile-*/<first 7 of rev>`), the one every einfile
# dependency of dowiz builds from; when it is absent, `cargo fetch --locked` in crates/dowiz-hub makes it.
# Refuses (rc 1) unless the directory's git HEAD is exactly the rev einfile.pin names: a checkout of another
# rev is never taken for it. einfile-root.prove.sh triggers each refusal.
set -u
ROOT=${1:-$(cd "$(dirname "$0")/../.." && pwd)}
REV=$(sed -n 's/^rev *= *//p' "$ROOT/einfile.pin" 2>/dev/null | head -1)
[ -n "$REV" ] || { echo "einfile-root: RED -- $ROOT/einfile.pin names no rev" >&2; exit 1; }
CO="${CARGO_HOME:-$HOME/.cargo}/git/checkouts"
SHORT=$(printf '%s' "$REV" | cut -c1-7)
find_root() {
  for d in "$CO"/einfile-*/"$SHORT"; do
    [ -d "$d" ] && [ "$(git -C "$d" rev-parse HEAD 2>/dev/null)" = "$REV" ] && { echo "$d"; return 0; }
  done
  return 1
}
find_root && exit 0
(cd "$ROOT/crates/dowiz-hub" && "${CARGO:-$HOME/.cargo/bin/cargo}" fetch --locked) > /dev/null 2>&1
find_root && exit 0
echo "einfile-root: RED -- no einfile checkout at $REV under $CO (cargo fetch in crates/dowiz-hub did not make one)" >&2
exit 1
