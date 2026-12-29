#!/usr/bin/env bash
# Miri over the only unsafe code of the workspace (crates/bindings/src/abi.rs). Nightly, not a gate.
#   scripts/miri.sh            the border tests must pass
#   scripts/miri.sh planted    an out-of-bounds read planted in cauce_new must be caught
set -euo pipefail
cd "$(dirname "$0")/.."
# Dated, so that a red night is our change and not the compiler's.
toolchain=nightly-2026-12-28
tests=2
rustup toolchain install "$toolchain" --profile minimal --component miri,rust-src
# The page frees nothing: it drops the whole worker.
export MIRIFLAGS=-Zmiri-ignore-leaks
run() { cargo "+$toolchain" miri test --locked -p cauce-bindings --lib abi::; }
log=$(mktemp)
trap 'rm -f "$log"' EXIT

if [ "${1:-}" != planted ]; then
  run 2>&1 | tee "$log"
  # No green without work.
  grep -q "test result: ok. $tests passed" "$log" || { echo "miri: expected $tests tests" >&2; exit 1; }
  exit 0
fi

file=crates/bindings/src/abi.rs
git diff --quiet -- "$file" || { echo "miri: $file has uncommitted changes" >&2; exit 1; }
trap 'git checkout -q -- "$file"; rm -f "$log"' EXIT
sed -i 's/from_raw_parts(bed, nx \* ny) };$/from_raw_parts(bed, nx * ny + 1) };/' "$file"
if git diff --quiet -- "$file"; then echo "miri: nothing was planted" >&2; exit 1; fi
if run > "$log" 2>&1; then echo "miri: the planted out-of-bounds read passed" >&2; exit 1; fi
grep -m3 -A3 "Undefined Behavior" "$log" || { tail -30 "$log"; echo "miri: it failed for another reason" >&2; exit 1; }
echo "miri: planted out-of-bounds read caught"
