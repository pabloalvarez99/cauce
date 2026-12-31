---
name: create-skill
description: Write, change or remove a guide in .agents/skills. Use before adding one or editing one.
---

# A guide holds judgment

## Before writing

- If a test or a check can enforce it, [add that](../add-a-test/SKILL.md)
  instead. A guide names the check in one line and does not repeat it.
- Name the mistake the guide would have prevented. Without one, do not add it.
- Read the other guides. Link to one rather than say it again, and never
  contradict it.

## Writing

- `.agents/skills/<name>/SKILL.md`, with `name` (the folder's) and `description`
  (when to use it) at the top.
- At most 60 lines. Plain English, short sentences.
- Every rule is true in the repository today: open the file that backs it, and
  cite it. A rule that is only a convention says so.
- A decision the maintainer has not taken is not a rule.
- Anyone who clones the repository can follow it: no private paths, machines or
  tools.
- Add it to the list in `CONTRIBUTING.md`.

## Later

When a file a guide cites changes, check the guide. Delete what is no longer
true or is now enforced. No test reads these files, so they go stale in silence.
