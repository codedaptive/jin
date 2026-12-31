# 0142: The store keeps five results and what live branches need

- **Date:** 2026-12-19
- **Decided by:** Bob (creator #12681, REQUIRED: "keep at most the last 5 results per test (per distinct input set),
  plus any result a live ref needs now (develop, each zone, each open request folder, each stable/release branch);
  drop every other row, and every row made by an older toolchain or tool version than the current one; prune on each
  run (bounded time). A miss just runs the test, so pruning can never give a wrong answer."). Written by Designer-Jin.
  The design is Bob's; the wording is mine.

## What changed

- **Rule 12.5** now keeps only three kinds of result for each test.
  - Its results on the 5 newest codes, made with the compiler and test tool versions this call's runner uses.
  - Every result a live branch or folder needs now, whatever versions made it.
  - Every result a kept receipt rests on.
- **The old exceptions are gone.** Failures, errors and disputes no longer stay past this bound "until passed" or
  "until forget". A live folder still on old code keeps its own failure, because it needs it now.
- **Results from an older compiler or test tool go,** unless a live branch or folder needs them.
- **Each call that saves prunes,** within one store write's deadline. What it does not reach in that time waits for
  the next call.

## How Bob's words are read, for him to check

- **"Live ref" is read in git's terms,** so Jin stays useful alone (product rule 1).
  - A live folder is each worktree git lists. That covers the clone and each open request folder.
  - A live branch is each local branch. That covers develop, each zone and each stable or release branch.
  - What a ref "needs now" is what the newest call in that folder, or at that branch's tip commit, confirmed or
    saved. Jin records that with each result. Working out every ref's needs afresh would cost a full check per ref,
    which is the slowness this ADR removes.
- **"Toolchain or tool version"** is read as the compiler and test tool the runner uses (rustc and cargo, Python and
  pytest, Swift). Jin's own version is handled by 12.3 (an older database).
- **A live ref overrides the toolchain drop.** Bob's two clauses meet at a release branch that pins an older compiler:
  its results are made by that older compiler, and it is a live ref. Dropping them would make every run of that
  branch rerun everything. So what a live ref needs is kept, whatever made it.

## Why

- **The stores are too large to check.** Omega's moot store is 2.3 GB and another is 8.4 GB, and checking them stalled
  proves for 37 to 46 minutes. Old rows are rarely reused and least trusted: older compilers and older dependencies.
- **Pruning is safe by construction.** A removed result is missing, and a missing result only runs the test (12.3,
  4.7).

## What it costs

- A compiler upgrade reruns every test the live refs do not hold.
- A folder that comes back after its branch was deleted reruns what it had.
