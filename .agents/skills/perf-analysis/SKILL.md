---
name: perf-analysis
description: Measure before and after making the solver or the page faster. Use for a performance change, or when an instruction budget or the slow-phone check fails.
---

# Speed, measured

## The engine

- `scripts/speed.py` counts instructions of the functions in
  `speed-budgets.json`, not time: counts barely move on a busy machine. It needs
  x86_64 Linux with hardware counters, and `ci.sh` does not run it.
- The budgets hold for the compiler and processor named in that file. Elsewhere
  it fails on that mismatch; compare the counts it prints for your branch and
  for `main` on your own machine.
- `--write` replaces the figures with your machine's. Do not commit that to make
  a failure go away; a raised budget needs its reason.
- Instructions do not see cache misses or gains from more threads. For those,
  time it (`crates/shallow/examples/scale.rs`, `web/scripts/bench.ts`),
  alternating old and new (A B B A) several times.

## The page

`web/test/browser/phone.test.ts` holds the limits on a slow phone: time to the
warning and to the map, and bytes of the first visit.

## Always

- One speed change, no change of behaviour with it.
- The same bits as before, or `ENGINE` is raised (`design-principles` skill).
- Put the before and after figures, and the machine, in the pull request.
- A shortcut that changes results is not a speed-up: it stays off by default.
