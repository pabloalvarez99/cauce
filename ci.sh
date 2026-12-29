#!/usr/bin/env bash
# Every check this repository has. GitHub Actions runs this same file.
set -euo pipefail
cd "$(dirname "$0")"
# The preview switch lets unfinished water into the page.
if [ -n "${CAUCE_PREVIEW:-}" ]; then echo "unset CAUCE_PREVIEW" >&2; exit 1; fi
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace --lib --target wasm32-unknown-unknown
python3 -m unittest discover -q -s scripts -p 'test_*.py'
python3 scripts/third_party.py --check
python3 scripts/quebradas.py --check
python3 scripts/history.py --check
if [ -f web/package.json ]; then
  cd web
  npm ci --no-audit --no-fund
  npm run lint
  npm test
  npm run build
  # The built page in a real browser: keyboard, large text, a slow phone, no signal.
  CHROMIUM="${CHROMIUM:-$(command -v chromium || command -v google-chrome)}" node --test --test-concurrency=1 test/browser/*.test.ts
fi
