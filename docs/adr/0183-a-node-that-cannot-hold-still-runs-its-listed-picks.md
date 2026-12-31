# 0183: A node that cannot hold still runs its listed picks

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #13304 (Kong on 90c4f859, follow-up to #13211; `prove.rs:248-255`,
  `level.rs:31`). Core asked to confirm that a failed listing blocks every pick of the node, or to narrow the block to
  the ids that build from the failed root. Neither is right.

## What changed

- **Rule 11.6** gains a paragraph. A node that does not hold because one of its roots cannot be listed still runs
  what it picked in the roots that were listed, and keeps their results. `--plan` lists them too.

## Why

- **Not holding is not running nothing.** Rule 11.6 already said the call goes on with the other roots. The code read
  "a node whose tests are in that root does not hold" as "run none of the node's picks", which is running less. The
  results of those picks are needed whatever happens: the node cannot hold until they pass, so skipping them only
  moves the same runs to a later call. A failure among them is news the caller should have now.
- **Narrowing cannot be done.** The failed root's tests are not known, so no test can be sorted into "built from it"
  and "not". Rule 11.6 opens with "unknown, never absent", so no test is left out on such a guess. That argues for
  running the listed picks, not for blocking them. Rule 14.1, which core cited, is about never falling back to
  running more, and does not decide this.
- **The exit and the node do not change.** The node does not hold, and the failed listing decides the exit (rule 9.1)
  as before.

## What it costs

The call runs the node's listed picks even though the node cannot hold this time. They are runs the next call would
otherwise make, and their results are kept.
