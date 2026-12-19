# 0150: `init` never offers a second declaration line

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12741 (cli #12733). It takes Orc's reading.

## What changed

- **Rule 9.12** gains a paragraph about a file whose `codechi:test` line names a word that `levels` does not list.
  - Such a file is not in `init`'s list of files that carry no declaration, nor in `--undeclared`'s output.
  - `init` names it as 3.6 does: the file, the word and the listed words.
  - Its fix is the word: changed to a listed level, or added to `levels`.

## Why

- **The two rules read two ways.** 3.6 says such a line "is read as no declaration", which is about how the file
  runs: at every level. 9.12 lists files that "carry no declaration" and prints a line for a script to apply. Read
  together, they would send a script to add a second `codechi:test` line to a file that already has one, leaving two
  declarations in one file.
- **The code already does this.** cli's `4dd4c06b` lists such a file neither as declared nor as undeclared, and warns
  with 3.6's line. This paragraph makes the spec say what the code does.

## What it costs

None.
