# 0319: A read of build output is no read that could make a build stale

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#42179, runners #42178). Bob may overturn it.

## What changed

- **Rule 11.6, the failed-build exception:** a path git does not track under the build output (`target`, `.build`,
  `.swiftpm`) is named beside a tool's own program, an interpreter and a package outside the repository as a read that
  never counts. A failed build that read only its own output read no file that could make it stale, so it is not kept,
  and that read does not count as a read of a file git does not track either.

## Why

The answer was already in the SPEC, but you had to read three passages together to find it. 11.6 keeps a failed build
only if it read a file that could make it stale. 11.8 says a path git does not track under the build output is never
an input and never counted as a read of an untracked file. 11.5 says a build never makes a result stale. Runners asked
which one wins. Nothing changes in behaviour; `rows_from_reads` already drops these reads. The sentence now says
outright what follows from the three. Counting build output would let every rebuild make the kept failure stale, so
it would never answer.

## What it costs

Nothing in code. The rule is stated where the exception is.
