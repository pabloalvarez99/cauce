#!/usr/bin/env bash
# Every check this repository has. `./ci.sh` runs all of it; GitHub Actions runs its parts side by side:
#   ./ci.sh rust | web | browser <access|safety|phone> | mutants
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

# node --test, counted: $1 is the part, the rest are test files relative to web/. Each file is
# noted as run, so that the gate sees one that no part takes.
counted() {
  local part=$1 tap="$PWD/target/${1//\//-}.tap"
  shift
  rm -f "$tap"
  (cd web && node --test --test-concurrency=1 --test-reporter=spec --test-reporter-destination=stdout \
    --test-reporter=tap --test-reporter-destination="$tap" "$@")
  ./scripts/gate.py tap "$part" "$tap"
  printf 'ran:web/%s\t1\n' "$@" >> "$GATE_REPORT"
}

# Every unit test file there is, whatever folder; the browser ones run apart.
unit_files() {
  (cd web && find test -name '*.test.*' -not -path 'test/browser/*' | sort)
}

rust() {
  cargo fmt --all --check
  cargo clippy --locked --workspace --all-targets -- -D warnings
  # The gate's own tests, then every crate.
  ./scripts/gate.py unittest
  ./scripts/gate.py rust
  checked wasm-build cargo build --locked --workspace --lib --target wasm32-unknown-unknown
  checked licences python3 scripts/third_party.py --check
  checked watercourses python3 scripts/quebradas.py --check
  checked history python3 scripts/history.py --check
}

web() {
  (cd web && npm ci --no-audit --no-fund && npm run lint && npm run wasm)
  local files
  files=()
  while IFS= read -r line || [ -n "$line" ]; do files+=("$line"); done < <(unit_files)
  counted web "${files[@]}"
  (cd web && npm run build)
}

# The built page in a real browser: keyboard, large text, a slow phone, no signal.
browser() {
  export CHROMIUM="${CHROMIUM:-$(command -v chromium || command -v google-chrome)}"
  counted "web-browser/$1" "test/browser/$1.test.ts"
}

# The tests can still fail: faults planted on purpose in a copy of the tree, then mutants of the
# Rust lines this branch changed.
mutants() {
  ./scripts/planted.py
  ./scripts/mutants.sh
}

# gate-parts.txt is the one list of parts: a whole run takes them all, and the gate
# fails unless gate.yml starts exactly those.
# Not `mapfile`: the bash that macOS ships (3.2) does not have it.
parts=()
while IFS= read -r line || [ -n "$line" ]; do parts+=("$line"); done < gate-parts.txt

run() {
  case "$1" in
    rust | web | mutants) "$1" ;;
    "browser "*)
      if [ -z "${built:-}" ]; then
        (cd web && npm ci --no-audit --no-fund && npm run build)
        built=1
      fi
      browser "${1#browser }"
      ;;
    *)
      echo "ci: unknown part: $1" >&2
      exit 1
      ;;
  esac
}

if [ $# -eq 0 ]; then
  for part in "${parts[@]}"; do run "$part"; done
  ./scripts/gate.py check
else
  # A job of gate.yml may hold several parts, joined by +.
  IFS=+ read -ra asked <<< "$*"
  for part in "${asked[@]}"; do
    read -ra words <<< "$part"
    run "${words[*]}"
  done
fi
