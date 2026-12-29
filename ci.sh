#!/usr/bin/env bash
# Every check this repository has. `./ci.sh` runs all of it; GitHub Actions runs its parts side by side:
#   ./ci.sh rust | web | browser <access|safety|phone>
set -euo pipefail
cd "$(dirname "$0")"
# The preview switch lets unfinished water into the page.
if [ -n "${CAUCE_PREVIEW:-}" ]; then echo "unset CAUCE_PREVIEW" >&2; exit 1; fi
# Never skip: a missing web is a failure, not a shorter run.
[ -f web/package.json ] || { echo "ci: web/package.json is missing" >&2; exit 1; }
# Each part writes how many checks it ran; the gate holds that against gate-minimums.json.
export GATE_REPORT="$PWD/target/gate-report.txt"
mkdir -p target && : > "$GATE_REPORT"

# A check with nothing to count: it notes that it ran and passed.
checked() {
  local part=$1
  shift
  "$@"
  printf '%s\t1\n' "$part" >> "$GATE_REPORT"
}

# node --test, counted: $1 is the part, the rest are test files, relative to web/.
counted() {
  local part=$1 tap="$PWD/target/${1//\//-}.tap"
  shift
  rm -f "$tap"
  (cd web && node --test --test-concurrency=1 --test-reporter=spec --test-reporter-destination=stdout \
    --test-reporter=tap --test-reporter-destination="$tap" "$@")
  ./scripts/gate.py tap "$part" "$tap"
}

rust() {
  cargo fmt --all --check
  cargo clippy --locked --workspace --all-targets -- -D warnings
  # The gate's own tests, then every crate.
  python3 -B -m unittest discover -s scripts -p 'test_*.py'
  ./scripts/gate.py rust
  checked wasm-build cargo build --locked --workspace --lib --target wasm32-unknown-unknown
  checked licences python3 scripts/third_party.py --check
  checked watercourses python3 scripts/quebradas.py --check
}

web() {
  (cd web && npm ci --no-audit --no-fund && npm run lint && npm run wasm)
  counted web 'test/*.test.ts'
  (cd web && npm run build)
}

# The built page in a real browser: keyboard, large text, a slow phone, no signal.
browser() {
  export CHROMIUM="${CHROMIUM:-$(command -v chromium || command -v google-chrome)}"
  counted "web-browser/$1" "test/browser/$1.test.ts"
}

case "${1:-all}" in
  all)
    rust
    web
    for file in access safety phone; do browser "$file"; done
    ./scripts/gate.py check
    ;;
  rust | web) "$1" ;;
  browser)
    (cd web && npm ci --no-audit --no-fund && npm run build)
    browser "$2"
    ;;
  *)
    echo "ci: unknown part: $1" >&2
    exit 1
    ;;
esac
