---
name: empirical-research
description: Before building on a new dataset, source or method. Open it, check its licence, and try the smallest thing that could show it does not work.
---

# Try to disprove it first

## Before writing code

1. Open the source itself: the file, its fields, its dates and gaps. A summary
   or a memory of it is not enough.
2. Read its licence. Data that may not be redistributed cannot be committed or
   published; what can be gets a row in `DATA.md`.
3. Name the simple method the result has to beat, and commit it with the rule,
   as in [Comparing with measurements](../blind-review/SKILL.md).
4. Build the smallest trial that could fail, on real cases.
5. Choose test cases by a rule, not by how they turn out.

## When reporting

- Keep apart what you read, what you measured and what you only suppose.
- A negative result is written down with its figures and the idea is dropped, as
  in `HYPOTHESIS.md`.
- A score that turns out to rest on a fault is marked void, not erased
  (`SCORING.md`, "A score that was seen and then voided").
- "I did not find it" [is a claim too](../not-found-is-a-claim/SKILL.md).

## Models to copy

`SCORING.md`, `HYPOTHESIS.md` and `CHANNEL_CHECK.md` each state the rule first.
No test enforces that order.
