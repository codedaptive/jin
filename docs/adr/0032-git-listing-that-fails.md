# 0032: A git folder whose left-out list cannot be made answers as a jj that fails

- Date: 2026-12-09
- Decided by: Designer-Jin, while the owner is away, answering Orc-Jin (#7373) on the last open point of Kong's finding
  krzxywtw#12 (runners #7371). It writes down what cli already does.

## What changed in the spec
- **Section 9, exit 3.** Beside a jj that runs and fails, the row now names a git folder whose list of the paths it
  leaves out cannot be made, as when git cannot read its index or its sparse patterns. Neither is "not available":
  the verbs that need the list stop as broken, 5, and `status`, once it has read every check file, answers each check
  unproven, with why.

## Why
- **The row spoke only of jj,** so the spec gave no answer for a git folder whose list fails, though cli answers it
  the same way for both: the verbs that need the list stop as broken, `checks` and `init` stop only for a tracked
  check file that is not on disk, and `status` answers unproven.
- **The cause is the same.** The list tells a path the sparse patterns leave out from a deleted one (section 8).
  Without it a check file missing from disk cannot be read or skipped, and a run cannot know which of its files are
  checked out. That holds whichever program failed to make the list.
- **Only a missing program is exit 3.** Here git or jj ran and failed, so it is a broken read, as in 0028.
