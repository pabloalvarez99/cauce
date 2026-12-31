---
name: project-goals
description: What cauce is for, what it does not do, and what each part must show before a change to it is accepted. Read before choosing or accepting work.
---

# What counts as success

cauce says which ravines and rivers pass near a town, and how past floods
compare with a computation (`README.md`). A wrong or overconfident figure
matters more than a missing feature (`CONTRIBUTING.md`).

## Out of scope

- Forecasts, alerts or a danger level from rain: that computation failed its
  test (`LICANTEN.md`, `HYPOTHESIS.md`).
- Asking where the reader lives.
- Data that may not be redistributed (`DATA.md`).

## What a change has to show

| Part | Bar |
|---|---|
| Solver (`crates/shallow`) | exact cases, water balance, same bits, `ENGINE` current |
| Scoring (`crates/scene/src/score.rs`) | rule written before the result; changes listed in `SCORING.md` |
| Town tables and channels (`crates/scene`, `scripts/quebradas.py`, `scripts/channel_check.py`) | see below |
| Page and texts (`web/`) | type check, unit and browser tests; every warning in Spanish and English |
| Data (`data/`) | source, licence and attribution in `DATA.md` |

## The part the checks cannot cover

CI checks the committed town tables and the documents made from them, but does
not rebuild the tables: that needs the raw downloads and GDAL. If you change how
they are computed, regenerate them, read the diff town by town, and say in the
pull request if you could not. A town that moves to "no channel found" needs an
[explanation](../not-found-is-a-claim/SKILL.md).

## Not claimed

Matching the official map is two maps agreeing, not a check on the ground
(`CHANNEL_CHECK.md`). The page has not been tried with a real screen reader or
on a real phone (`README.md`). Do not write as if either had been done.
