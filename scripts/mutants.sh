#!/usr/bin/env bash
# Mutants of the Rust lines this branch changed since origin/main (on main itself, the last push's):
# each must be caught by a test.
# One that survives, or that runs out of time, is red. Exclusions, with their reason, are in
# .cargo/mutants.toml. The faults of scripts/planted.py run before this and are never zero work.
set -euo pipefail
cd "$(dirname "$0")/.."
version=27.1.0
# Of the official release of sourcefrog/cargo-mutants; a new version is a new line here.
sha256=dfe6dc37d0342c891d2829b5a695aa57c2d0edecef7e7d0399a30cc6e206411e
asset=cargo-mutants-x86_64-unknown-linux-gnu.tar.gz

base=$(git merge-base origin/main HEAD) ||
  { echo "mutants: no common commit with origin/main; fetch it, with its history" >&2; exit 1; }
# On main itself (the push that lands a merge) nothing is ahead of origin/main, and zero lines would
# pass for tested. What the push brought counts then. GitHub writes where it started from in the file
# of the event (`before`, all zeros for a new branch). Anywhere else nobody knows that, and only the
# last commit is taken, against its first parent.
if [ "$base" = "$(git rev-parse HEAD)" ]; then
  before=
  if [ -n "${GITHUB_EVENT_PATH:-}" ]; then
    before=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1])).get("before", ""))' "$GITHUB_EVENT_PATH")
  fi
  if [[ $before =~ [^0] ]]; then
    base=$(git merge-base "$before" HEAD) ||
      { echo "mutants: the push started from $before, which is not in this history" >&2; exit 1; }
  else
    base=$(git rev-parse --verify HEAD^1) || { echo "mutants: HEAD has no parent to compare with" >&2; exit 1; }
  fi
fi
mkdir -p target/tools
diff=target/tools/mutants.diff
# cargo-mutants reads a/ and b/ paths. A git setting (diff.mnemonicPrefix, diff.noprefix) writes others,
# and then it finds nothing to mutate and passes; so the form of the diff is fixed here.
plain=(diff --no-ext-diff --no-textconv --no-color --src-prefix=a/ --dst-prefix=b/)
# The working tree against the base, so that what is not committed yet counts too.
git -c diff.mnemonicPrefix=false -c diff.noprefix=false "${plain[@]}" "$base" -- '*.rs' > "$diff"
while IFS= read -r file; do
  git -c diff.mnemonicPrefix=false -c diff.noprefix=false "${plain[@]}" --no-index -- /dev/null "$file" >> "$diff" || [ $? = 1 ]
done < <(git ls-files --others --exclude-standard -- '*.rs')
if [ ! -s "$diff" ]; then echo "0 mutants: no Rust source changed"; exit 0; fi

[ "$(uname -s)-$(uname -m)" = Linux-x86_64 ] ||
  { echo "mutants: cargo-mutants is pinned for x86_64 Linux only; GitHub runs it" >&2; exit 1; }
if [ ! -f "target/tools/$version-$asset" ]; then
  curl -fsSL --retry 3 -o target/tools/download \
    "https://github.com/sourcefrog/cargo-mutants/releases/download/v$version/$asset"
  mv target/tools/download "target/tools/$version-$asset"
fi
# Checked every time, the cached copy too.
echo "$sha256  target/tools/$version-$asset" | sha256sum --check --quiet ||
  { echo "mutants: the download is not the pinned release" >&2; rm -f "target/tools/$version-$asset"; exit 1; }
unpacked=$(mktemp -d)
trap 'rm -rf "$unpacked"' EXIT
tar -xzf "target/tools/$version-$asset" -C "$unpacked" cargo-mutants
start=$SECONDS
status=0
# A mutant that hangs is red like a survivor. Without a fixed limit cargo-mutants waits five times the
# unmutated run, and one hang in the solver alone would fill the 12 minutes of the job.
"$unpacked/cargo-mutants" mutants --in-diff "$diff" --jobs 2 --no-shuffle --timeout 180 --output target/mutants \
  --cargo-arg=--locked || status=$?
echo "mutants: took $((SECONDS - start)) s"
exit "$status"
