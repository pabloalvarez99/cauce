---
name: protective-warning
description: Add or change a text that protects people (a warning, a limit of what the page knows, where to go for help), or a default the page assumes.
---

# What protects people

`web/test/browser/safety-texts.ts` holds every protective text, written out on
purpose and not imported from the page: rewording or deleting one there fails
`web/test/browser/safety.test.ts`, in both languages, phone and desktop.

## Steps

1. Change the text in `web/src/i18n.ts` and its copy in the list, with what it
   sits `above`.
2. Say when it shows (`when`: without water, with it, unfinished) and for which
   group of towns (`town`). A state the test does not open is not checked.
3. `./ci.sh "browser safety"`, after seeing it fail with the text removed.

## Rules the page keeps

- No danger level from rain; no data never reads as safe (`CONTRIBUTING.md`).
- Travel times of past floods are in none of the page's own texts
  (`web/test/story.test.ts`).
- Our own sentences stay under 15 words; official words are quoted as written
  (`web/test/plain.test.ts`).
- The line that says to follow SENAPRED in an emergency is in the `noscript` of
  `web/index.html`, for when the script does not run. Keep it there.

## Also

- Say what to do in words a person can follow today.
- Whatever the page assumes while something is unanswered must protect at least
  as much as "I don't know".
- Hide no warning to fix a layout. Fix the layout.
