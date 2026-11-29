#!/bin/sh
# EINFILE-PIN: dowiz builds against ONE einfile revision, the one `einfile.pin` names.
#   sh tools/gates/einfile-pin.sh [ROOT]     (ROOT = a git work tree; default this repo)
# Refuses (exit 1), naming the file:
#   - a pin whose rev is not 40 hex digits, whose version is not x.y.z, or with no repo or crates;
#   - in any tracked Cargo.toml whose own package is not an einfile crate: a dependency on an einfile crate
#     (`einstore`, `einfile-*`) that is not `{ git = <repo>, rev = <rev> }` inline, one in table form
#     (`[dependencies.einstore]`, which this reader does not read), or one the pin's crate list lacks;
#   - in any tracked Cargo.lock beside such a manifest: an einfile crate whose source is not
#     `git+<repo>?rev=<rev>#<rev>` (none = a path copy) or whose version is not the pin's;
#   - a tree where no manifest names the pin at all (a gate that counted nothing).
# einfile-pin.prove.sh triggers each refusal before this gate is trusted.
set -u
ROOT=${1:-$(cd "$(dirname "$0")/../.." && pwd)}
PIN="$ROOT/einfile.pin"
[ -f "$PIN" ] || { echo "einfile-pin: RED -- no $PIN"; exit 1; }
val() { sed -n "s/^$1 *= *//p" "$PIN" | head -1; }
REPO=$(val repo); REV=$(val rev); VER=$(val version); CRATES=$(val crates)
printf '%s' "$REV" | grep -qE '^[0-9a-f]{40}$' || { echo "einfile-pin: RED -- einfile.pin rev '$REV' is not 40 hex digits"; exit 1; }
printf '%s' "$VER" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$' || { echo "einfile-pin: RED -- einfile.pin version '$VER' is not x.y.z"; exit 1; }
[ -n "$REPO" ] && [ -n "$CRATES" ] || { echo "einfile-pin: RED -- einfile.pin needs repo and crates"; exit 1; }
SRC="git+$REPO?rev=$REV#$REV"
fail=0; deps=0; locks=0
is_lib() { # is_lib <manifest>: its own package is an einfile crate (the library's business, never judged here)
  n=$(awk '/^\[package\]/{p=1;next} /^\[/{p=0} p&&/^name *=/{gsub(/[" ]/,"");sub(/^name=/,"");print;exit}' "$1")
  case " $CRATES " in *" $n "*) return 0 ;; esac; return 1
}
for m in $(git -C "$ROOT" ls-files 'Cargo.toml' '*/Cargo.toml'); do
  f="$ROOT/$m"; is_lib "$f" && continue
  out=$(awk -v repo="$REPO" -v rev="$REV" -v crates=" $CRATES " -v m="$m" '
    /^\[/ { sec = /dependencies\]$/ ? 1 : 0
            if ($0 ~ /dependencies\.(einstore|einfile-[a-z0-9-]+)\]/) print "BAD " m ": table-form dependency " $0 " (write it inline)"
            next }
    sec && match($0, /^[ \t]*(einstore|einfile-[a-z0-9-]+)[ \t]*=/) {
      k = $0; sub(/^[ \t]*/, "", k); sub(/[ \t]*=.*/, "", k)
      if (index(crates, " " k " ") == 0) print "BAD " m ": " k " is not in the pin'"'"'s crate list"
      else if ($0 ~ /path *=/ || index($0, "git = \"" repo "\"") == 0 || index($0, "rev = \"" rev "\"") == 0)
        print "BAD " m ": " k " is not { git = " repo ", rev = " rev " }"
      else print "OK"
    }' "$f")
  deps=$((deps + $(printf '%s\n' "$out" | grep -c '^OK')))
  bad=$(printf '%s\n' "$out" | grep '^BAD ' | sed 's/^BAD //')
  [ -n "$bad" ] && { printf '%s\n' "$bad"; fail=1; }
done
for l in $(git -C "$ROOT" ls-files 'Cargo.lock' '*/Cargo.lock'); do
  d=$(dirname "$ROOT/$l"); [ -f "$d/Cargo.toml" ] && is_lib "$d/Cargo.toml" && continue
  out=$(awk -v src="$SRC" -v ver="$VER" -v l="$l" -v crates=" $CRATES " '
    function judge() { if (name != "" && index(crates, " " name " ") > 0) {
        if (source != src) print "BAD " l ": " name " source \"" source "\" is not " src
        else if (version != ver) print "BAD " l ": " name " version " version " is not the pin'"'"'s " ver
        else print "OK" } }
    /^\[\[package\]\]/ { judge(); name = ""; version = ""; source = ""; next }
    /^name = /    { name = $3; gsub(/"/, "", name) }
    /^version = / { version = $3; gsub(/"/, "", version) }
    /^source = /  { source = $3; gsub(/"/, "", source) }
    END { judge() }' "$ROOT/$l")
  locks=$((locks + $(printf '%s\n' "$out" | grep -c '^OK')))
  bad=$(printf '%s\n' "$out" | grep '^BAD ' | sed 's/^BAD //')
  [ -n "$bad" ] && { printf '%s\n' "$bad"; fail=1; }
done
[ "$fail" -eq 0 ] || { echo "einfile-pin: RED -- see the lines above"; exit 1; }
[ "$deps" -gt 0 ] || { echo "einfile-pin: RED -- no manifest names the pin (0 dependencies counted)"; exit 1; }
echo "einfile-pin: GREEN -- $deps dependencies and $locks lock entries at $REV ($VER)"
