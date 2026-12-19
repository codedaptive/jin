# 0065: Reach on Ting, and one build for a Cargo workspace's checks

- **Date:** 2026-12-12
- **Decided by:** the owner, through creator (2026-12-12): "throughput is the first job; nothing here waits on anyone's
  approval". Creator put two things ahead of all other work: `--reach` on Ting 1.0.0's `ccting affected`, and one
  build when one `ccjin run` names several checks of one Cargo workspace. The fail-closed rules are the owner's own, from
  the Gortex missions (2026-11-28, Jin item 2), which said they apply "to `--reach` when it resumes". The details
  below are Designer-Jin's, while the owner is away.

## What changed in the spec

- Section 13, `--reach`: Jin asks Ting (`ccting affected --json`) in place of Tessera (`ts affected`). The check runs
  whole when Ting's index is not current (`ccting checkpoint`, a stale file, an answer cut short by depth), when a
  changed path is not in Ting's index, when a covered file was deleted or renamed since the base, and when Ting names
  no test of the check. The reasons Ting gives that its answer may be incomplete are recorded in the reach receipt.
- Section 7: the receipt's `selection` for `reach` holds those reasons.
- Section 11: "One build for a Cargo workspace's checks".
- Sections 1, 2, 6, 17, 20 and 21: Ting named where Tessera was named for reach. Acceptance item 27 gains the new
  whole-run cases; item 46 is new.

## Why

**Ting.** Ting 1.0.0 is installed on every machine, and `ccting affected` takes changed files and returns the test
files that reach them. Every join today reruns whole check groups, 45 to 60 minutes under load. Its answer carries a
`completeness` list. On jin itself it is never empty: thousands of names it could not bind, edges bound by name
only, dynamic dispatch. Running whole on any of those would make reach run whole every time. They are the limits of
any call graph, and they were Tessera's limits too, so the answer stands where they are the only reasons. They are
recorded in the receipt, and proof by reach counts only where the caller asks with `--reach-ok`. The reasons that say
the answer is about other code (a stale index, a path not in the index, a depth cut) make the check run whole.

**Failing closed.** the owner's words: the closure "includes the old paths of renamed and deleted files", and "an empty
plan is sealed as empty, never taken as 'run nothing because nothing matched'". Ting's index holds only the code as it
is, so it cannot place an old path, and the check runs whole. Where Ting names no test, the reading taken is the
closed one: the check runs whole, since a reach receipt that ran no test would prove the change on nothing.

**One build.** Each check now builds its own test binaries in turn. Creator's figures from Ting's zone run: about
715 s of 969 s inside checks went to compiling. One `cargo test --no-run` over the union builds them in one go, in
parallel, and each check's own command then finds its binaries built. Running each check's own command keeps what the
receipt says true: where the union resolves a package's features differently from the check alone, cargo builds the
check's form, and the test runs as the check declares it. The shared build gives no verdict, so a compile error
in one package fails only the checks that build it.

## What it costs

A reach answer is only as good as Ting's graph. A test reached only through a call Ting cannot see is not run, and
the receipt says which kinds of call it could not see. A change no test reaches runs the whole check. The shared
build saves nothing where the checks' features differ, and its time is not in any check's own time, so the slow-test
measure (section 16) does not see it.
