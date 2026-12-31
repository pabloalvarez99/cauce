---
name: design-principles
description: The tradeoffs and limits that decide a design. Read before proposing, making or reviewing a change to what cauce computes, shows or collects.
---

# What a design must keep

The rules for a change are in `CONTRIBUTING.md`: no danger level from rain, no
data never reads as safe, every result with its uncertainty, time and source, no
accounts or tracking. Read them first. This is what decides the rest.

## Tradeoffs

- A warning that is seen beats a shorter text. Simplifying may not drop or bury
  [one](../protective-warning/SKILL.md).
- The official map comes first. A computed line is a second layer that says it
  can fail, and it is left out where it fails too often, as in Antofagasta
  (`publishes_lines` in `crates/scene/src/towns.rs`).
- Exact beats fast in anything published. An approximate shortcut such as
  `--film-mm` stays off by default (`web/scripts/pack.ts` refuses a run noted as
  using it).
- If a simpler method wins, the page and the documents say so (`SCORING.md`).

## Limits of the engine

- Water is neither made nor lost. A run that does not balance is an error, not a
  picture (`crates/bindings/src/lib.rs`, `scripts/score_run.py`).
- Same inputs, same bits: native and WASM, any thread count. When bits change,
  raise `ENGINE`; stored frames are then recomputed
  (`crates/shallow/tests/engine.rs`, `web/scripts/inputs.ts`).
- An event with an estimated inflow shows water as three complete, scored
  scenarios or shows none (`publishable` in `web/src/range.ts`).

## Defaults

- Ask for no address or location. No test enforces this.
- Few dependencies, with permissive licences (`THIRD_PARTY.md`).
- `unsafe` stays at the WASM border (`crates/bindings/src/abi.rs`).
