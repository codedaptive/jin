# 0028: In a jj folder, jj not installed is exit 3

- Date: 2026-12-08
- Decided by: Designer-Jin, answering Coord-cli #6832 (#6833) and #6943, from Kong's review of cli uppnqzxv#3.

## What changed in the spec
- **Section 9, exit 3.** In a jj folder where jj is not installed, every verb that reads the folder (`checks`,
  `init`, `run`, `learn`, `status`, `show` by check) answers exit 3, naming jj. A jj that runs and fails stays 5.

## Why
- **In a jj folder every check's code is read through jj** (section 8: a left-out path is as `@` holds it), so jj is
  a tool every check there needs, and a missing tool is `not available`, exit 3 (section 9, section 20 item 8).
- **One missing program, one answer.** Before, checks and init exited 5, status 6 and show 5 for the same cause.
- **The folder is read once for all checks,** so status answers 3 even for a check whose own cover would not need the
  left-out listing.
- A jj that runs and fails is a broken read, exit 5, as already ruled (#6718).
