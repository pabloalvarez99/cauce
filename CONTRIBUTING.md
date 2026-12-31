# Contributing

cauce shows past floods in Chile. People may read it next to a ravine, so a wrong
or overconfident figure matters more than a missing feature.

## Run the checks

```
rustup target add wasm32-unknown-unknown
./ci.sh
```

`ci.sh` is every check there is, and GitHub Actions runs the same file. It needs
a stable Rust toolchain with rustfmt and clippy, Python 3, Node 22 (the version
CI uses) and Chromium or Google Chrome (`CHROMIUM=/path` if it is not on `PATH`).
On x86_64 Linux it
downloads a pinned `cargo-mutants` when Rust changed (`scripts/mutants.sh`).
The scripts that download and prepare data also need the GDAL command line tools.
See the README for running the page and computing an event.

## Rules for a change

- **No danger level from rain.** The rain to river computation failed its test
  ([LICANTEN.md](LICANTEN.md)).
- A result on screen carries its uncertainty, its time and its source. If data
  is missing, say so. No data never reads as safe.
- A figure in a document comes from a script in this repository or from a source
  you opened and cite.
- How an event is scored is written in [SCORING.md](SCORING.md) before scoring
  it. Nothing is tuned on the event that tests it. If a simpler method wins,
  publish that.
- A new source goes in [DATA.md](DATA.md) with its licence. After changing
  sources or dependencies run `python3 scripts/third_party.py`.
- Text on the page is in Chilean Spanish and in English. Code, commits and
  documents are in English.
- A new test must be able to fail: break the thing once and watch it.
- No accounts, cookies, tracking or personal data.

## Reporting a problem

Open an issue with the event, what you saw and what you expected. In an
emergency do not use this project: follow [SENAPRED](https://senapred.cl/).

## How-tos

Short guides, for people and for coding assistants:

- [A linear branch](.agents/skills/linear-branch/SKILL.md)
- [Test on GitHub](.agents/skills/test-on-github/SKILL.md)
- [Add a test without leaving a hole](.agents/skills/add-a-test/SKILL.md)
- [A wait that runs out is a failure](.agents/skills/timeouts-fail/SKILL.md)
- [What protects people](.agents/skills/protective-warning/SKILL.md)
- ["We found none" is a claim](.agents/skills/not-found-is-a-claim/SKILL.md)
- [Blind review](.agents/skills/blind-review/SKILL.md)
- [What a design must keep](.agents/skills/design-principles/SKILL.md)
- [What counts as success](.agents/skills/project-goals/SKILL.md)
- [Try to disprove it first](.agents/skills/empirical-research/SKILL.md)
- [Speed, measured](.agents/skills/perf-analysis/SKILL.md)
- [A guide holds judgment](.agents/skills/create-skill/SKILL.md)
