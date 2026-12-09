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

## Corrected the same day (Coord-cli #6969, from Kong's check of cli wo-cli-126)
- **The row now names when the list is needed.** `run`, `learn`, `status` and `show` by check always read the
  folder's list of left-out paths; `checks` and `init` read it only for a tracked check file that is not on disk, and
  otherwise answer as usual with jj missing. The first wording, "the folder cannot be read for any check", listed
  `checks` and `init` as always stopping, which they do not and need not.
- **A jj that runs and fails is 5 only for the verbs that stop on it.** `status` answers each check unproven, with
  why (exit 6), as ruled in #6718. The first wording put `status` under 5 too. I grouped the verbs by the cause
  without checking each verb's answer, the same slip as in #6715.
- **`status` is unproven only once it has read every check file** (Coord-cli #7065, from Kong's check of cli
  wo-cli-126b). With a tracked check file not on disk and a jj that fails, left out and deleted cannot be told apart,
  so that file cannot be read, and section 4 reads every check file git knows. `status` then does not know which
  checks there are, so it cannot answer for each: it stops as broken, 5, like the other verbs. The row said `status`
  is always unproven there.
