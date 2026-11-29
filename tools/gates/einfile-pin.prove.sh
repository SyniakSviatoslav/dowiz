#!/bin/sh
# einfile-pin's proof: each refusal is triggered in a scratch git tree before the gate is trusted.
#   clean -> 0; a path dependency, another rev, a table-form dependency, a crate the pin does not list,
#   a lock entry with no source,
#   a lock version the pin does not name, a malformed pin, and a tree where nothing names the pin -> 1 each.
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
SCRATCH=$(mktemp -d)
trap 'rm -rf "$SCRATCH"' EXIT
R="$SCRATCH/r"
REPO=https://github.com/SyniakSviatoslav/Einfile
REV=56a8846f50e0fcab0b0191caedb74d7230320557
fail=0
dep="einstore = { git = \"$REPO\", rev = \"$REV\" }"
src="git+$REPO?rev=$REV#$REV"
tree() { # tree <manifest dep line> <lock source line or "-"> <lock version>
  rm -rf "$R"; mkdir -p "$R/app" "$R/lib/einstore"
  printf 'repo = %s\nrev = %s\nversion = 0.1.0\ncrates = einstore einfile-image\n' "$REPO" "$REV" > "$R/einfile.pin"
  # A feature named like a crate is not a dependency: the clean case holds one.
  # The consumer is named like an einfile crate (as the conformance fixture is): its own lock row has no
  # source, and neither its manifest nor that row is the pin's business.
  printf '[package]\nname = "einfile-app"\n\n[features]\neinstore = ["dep:einstore"]\n\n[dependencies]\n%s\n' "$1" \
    > "$R/app/Cargo.toml"
  { printf 'version = 4\n\n[[package]]\nname = "einfile-app"\nversion = "0.0.1"\n\n'
    printf '[[package]]\nname = "einstore"\nversion = "%s"\n' "$3"
    [ "$2" = - ] || printf 'source = "%s"\n' "$2"; } > "$R/app/Cargo.lock"
  # A library copy's own manifest is the library's business: never judged.
  printf '[package]\nname = "einstore"\n\n[dependencies]\neinfile-image = { path = "../einfile-image" }\n' \
    > "$R/lib/einstore/Cargo.toml"
}
want() { # want <rc> <label> <text the refusal must print: its own reason, not another one>
  git -C "$R" init -q && git -C "$R" add -A
  sh "$HERE/einfile-pin.sh" "$R" > "$SCRATCH/out" 2>&1; rc=$?
  echo "prove: $2 -> rc=$rc (want $1): $(grep -F -- "$3" "$SCRATCH/out" | head -1)"
  [ "$rc" -eq "$1" ] && grep -qF -- "$3" "$SCRATCH/out" || { cat "$SCRATCH/out"; fail=1; }
}
tree "$dep" "$src" 0.1.0; want 0 clean "GREEN -- 1 dependencies and 1 lock entries"
tree 'einstore = { path = "../lib/einstore" }' "$src" 0.1.0; want 1 "path dependency" "einstore is not {"
tree "einstore = { git = \"$REPO\", rev = \"0123456\" }" "$src" 0.1.0; want 1 "another rev" "einstore is not {"
tree "[dependencies.einstore]" "$src" 0.1.0; want 1 "table-form dependency" "table-form dependency"
tree "einfile-kv = { git = \"$REPO\", rev = \"$REV\" }" "$src" 0.1.0
want 1 "crate not in the pin's list" "einfile-kv is not in the pin's crate list"
tree "$dep" - 0.1.0; want 1 "lock entry without a source" "einstore source \"\""
tree "$dep" "$src" 0.2.0; want 1 "lock version not the pin's" "einstore version 0.2.0"
tree "$dep" "$src" 0.1.0; printf 'repo = %s\nrev = 56a8846\nversion = 0.1.0\ncrates = einstore\n' "$REPO" > "$R/einfile.pin"
want 1 "malformed pin" "is not 40 hex digits"
tree 'libc = "0.2"' - 0.1.0; rm "$R/app/Cargo.lock"; want 1 "nothing names the pin" "0 dependencies counted"
[ "$fail" -eq 0 ] && echo "einfile-pin.prove: GREEN -- 9 of 9 cases" || echo "einfile-pin.prove: RED"
exit "$fail"
